//! Proxy settings page under Gravecord > Proxy.

use super::i18n::{is_ru, tr};
use super::render::radio_dot;
use super::{ButtonKind, button, color, divider, info_notice};
use crate::editor::Editor;
use crate::ui::{Root, editor_style, icon};
use dc_http::proxy::{ProxyConfig, ProxyScheme, TestResult};
use gpui::{
    AnyElement, Context, Entity, Focusable as _, FontWeight, SharedString, Window, div, prelude::*,
    px,
};

pub(in crate::ui) struct ProxySettingsState {
    enabled: bool,
    scheme: ProxyScheme,
    fallback_to_direct: bool,
    show_password: bool,
    host: Entity<Editor>,
    port: Entity<Editor>,
    username: Entity<Editor>,
    password: Entity<Editor>,
    connect_timeout_ms: Entity<Editor>,
    reconnect_interval_ms: Entity<Editor>,
    error: Option<String>,
    testing: bool,
    test_status: Option<(bool, String)>,
    saved_notice: Option<String>,
}

impl ProxySettingsState {
    fn from_config(cfg: &ProxyConfig, cx: &mut Context<Root>) -> Self {
        let make = |text: &str, masked: bool, cx: &mut Context<Root>| {
            cx.new(|cx| {
                let mut editor = Editor::new(editor_style(), cx);
                editor.set_keeps_text(true);
                editor.set_masked(masked);
                editor.set_single_line(true);
                editor.set_text(text);
                editor
            })
        };
        Self {
            enabled: cfg.enabled,
            scheme: cfg.scheme,
            fallback_to_direct: cfg.fallback_to_direct,
            show_password: false,
            host: make(&cfg.host, false, cx),
            port: make(&cfg.port.to_string(), false, cx),
            username: make(&cfg.username, false, cx),
            password: make(&cfg.password, true, cx),
            connect_timeout_ms: make(&cfg.connect_timeout_ms.to_string(), false, cx),
            reconnect_interval_ms: make(&cfg.reconnect_interval_ms.to_string(), false, cx),
            error: None,
            testing: false,
            test_status: None,
            saved_notice: None,
        }
    }
}

fn heading(text: &'static str) -> AnyElement {
    div()
        .pb(px(20.))
        .text_size(px(24.))
        .line_height(px(32.))
        .font_weight(FontWeight(500.))
        .text_color(color("--text-strong"))
        .child(text)
        .into_any_element()
}

fn field_label(text: &'static str) -> AnyElement {
    div()
        .text_size(px(12.))
        .font_weight(FontWeight(700.))
        .text_color(color("--text-muted"))
        .child(text.to_uppercase())
        .into_any_element()
}

fn input_box(editor: &Entity<Editor>, focused: bool) -> gpui::Div {
    div()
        .relative()
        .w_full()
        .h(px(38.))
        .rounded(px(8.))
        .border_1()
        .border_color(if focused {
            color("--text-link")
        } else {
            color("--input-border-default")
        })
        .bg(color("--input-background-default"))
        .flex()
        .items_center()
        .px(px(10.))
        .child(div().flex_1().min_w(px(0.)).child(editor.clone()))
}

fn switch_pill(id: &'static str, on: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .w(px(44.))
        .h(px(24.))
        .rounded(px(12.))
        .p(px(3.))
        .bg(if on {
            color("--control-primary-background-default")
        } else {
            color("--background-mod-strong")
        })
        .cursor_pointer()
        .flex()
        .items_center()
        .when(on, |d| d.justify_end())
        .child(div().size(px(18.)).rounded(px(9.)).bg(color("--white")))
}

fn pressable(id: &'static str, text: &'static str, kind: ButtonKind) -> gpui::Stateful<gpui::Div> {
    div()
        .id(SharedString::from(format!("{id}-press")))
        .flex_none()
        .child(button(id, text, kind))
}

impl Root {
    fn ensure_proxy_state(&mut self, cx: &mut Context<Self>) -> &ProxySettingsState {
        if self.proxy_settings.is_none() {
            let cfg = dc_http::proxy::get();
            self.proxy_settings = Some(ProxySettingsState::from_config(&cfg, cx));
        }
        self.proxy_settings.as_ref().expect("initialized above")
    }

    fn draft_proxy_settings(&self, cx: &gpui::App) -> Result<ProxyConfig, String> {
        let state = self
            .proxy_settings
            .as_ref()
            .ok_or_else(|| tr("Proxy settings not initialized", "Настройки прокси не инициализированы").to_owned())?;
        let host = state.host.read(cx).text().trim().to_owned();
        let port = state
            .port
            .read(cx)
            .text()
            .trim()
            .parse::<u16>()
            .ok()
            .filter(|p| *p > 0)
            .ok_or_else(|| {
                tr(
                    "Port must be a number between 1 and 65535",
                    "Порт должен быть числом от 1 до 65535",
                )
                .to_owned()
            })?;
        let connect_timeout_ms = state
            .connect_timeout_ms
            .read(cx)
            .text()
            .trim()
            .parse::<u64>()
            .map_err(|_| {
                tr(
                    "Connect timeout must be a valid number (ms)",
                    "Таймаут подключения должен быть числом (мс)",
                )
                .to_owned()
            })?;
        let reconnect_interval_ms = state
            .reconnect_interval_ms
            .read(cx)
            .text()
            .trim()
            .parse::<u64>()
            .map_err(|_| {
                tr(
                    "UDP reconnect interval must be a valid number (ms)",
                    "Интервал переподключения UDP должен быть числом (мс)",
                )
                .to_owned()
            })?;
        let cfg = ProxyConfig {
            enabled: state.enabled,
            scheme: state.scheme,
            host,
            port,
            username: state.username.read(cx).text().trim().to_owned(),
            password: state.password.read(cx).text().to_owned(),
            fallback_to_direct: state.fallback_to_direct,
            connect_timeout_ms,
            reconnect_interval_ms,
        };
        cfg.validate().map_err(|e| translate_validate_error(e).to_owned())?;
        Ok(cfg)
    }

    pub(in crate::ui) fn handle_proxy_test_result(
        &mut self,
        res: TestResult,
        cx: &mut Context<Self>,
    ) {
        if let Some(state) = &mut self.proxy_settings {
            state.testing = false;
            let tcp_part = if res.tcp_ok {
                if is_ru() {
                    format!("TCP OK ({} мс)", res.tcp_ms.unwrap_or(0))
                } else {
                    format!("TCP OK ({} ms)", res.tcp_ms.unwrap_or(0))
                }
            } else {
                let err = res
                    .tcp_error
                    .as_deref()
                    .unwrap_or_else(|| tr("error", "ошибка"));
                if is_ru() {
                    format!("Ошибка TCP: {err}")
                } else {
                    format!("TCP failed: {err}")
                }
            };
            let msg = match res.udp_ok {
                Some(true) => format!("{tcp_part}  •  UDP OK"),
                Some(false) => {
                    let err = res
                        .udp_error
                        .as_deref()
                        .unwrap_or_else(|| tr("error", "ошибка"));
                    if is_ru() {
                        format!("{tcp_part}  •  Ошибка UDP: {err}")
                    } else {
                        format!("{tcp_part}  •  UDP failed: {err}")
                    }
                }
                None => tcp_part,
            };
            let all_ok = res.tcp_ok && res.udp_ok != Some(false);
            state.test_status = Some((all_ok, msg));
            cx.notify();
        }
    }

    pub(super) fn proxy_page(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        self.ensure_proxy_state(cx);
        let state = self.proxy_settings.as_ref().expect("initialized");
        let enabled = state.enabled;
        let scheme = state.scheme;
        let fallback = state.fallback_to_direct;
        let show_pass = state.show_password;
        let testing = state.testing;
        let error = state.error.clone();
        let test_status = state.test_status.clone();
        let saved_notice = state.saved_notice.clone();
        let host = state.host.clone();
        let port = state.port.clone();
        let username = state.username.clone();
        let password = state.password.clone();
        let connect_timeout_ms = state.connect_timeout_ms.clone();
        let reconnect_interval_ms = state.reconnect_interval_ms.clone();

        password.update(cx, |e, _| e.set_masked(!show_pass));

        let host_focused = host.focus_handle(cx).is_focused(window);
        let port_focused = port.focus_handle(cx).is_focused(window);
        let user_focused = username.focus_handle(cx).is_focused(window);
        let pass_focused = password.focus_handle(cx).is_focused(window);
        let timeout_focused = connect_timeout_ms.focus_handle(cx).is_focused(window);
        let reconnect_focused = reconnect_interval_ms.focus_handle(cx).is_focused(window);

        let radio_row = |id: &'static str, title: &'static str, desc: &'static str, selected: bool| {
            div()
                .id(id)
                .p(px(12.))
                .rounded(px(8.))
                .bg(if selected {
                    color("--background-surface-higher")
                } else {
                    color("--background-base-low")
                })
                .border_1()
                .border_color(if selected {
                    color("--border-strong")
                } else {
                    color("--border-subtle")
                })
                .cursor_pointer()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(radio_dot(selected))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(15.))
                                .font_weight(FontWeight(500.))
                                .text_color(color("--text-strong"))
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(color("--text-subtle"))
                                .child(desc),
                        ),
                )
        };

        vec![div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(heading(tr("Proxy", "Прокси")))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .font_weight(FontWeight(500.))
                                    .text_color(color("--text-strong"))
                                    .child(tr("Enable Proxy", "Включить прокси")),
                            )
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .text_color(color("--text-subtle"))
                                    .child(tr(
                                        "Route REST, Gateway, CDN, and Voice/Go Live traffic through a proxy without external hooks.",
                                        "Направлять трафик REST, Gateway, CDN и голоса/демонстрации экрана через прокси без сторонних хуков.",
                                    )),
                            ),
                    )
                    .child(
                        switch_pill("settings-proxy-enable", enabled).on_click(cx.listener(
                            |this, _, _, cx| {
                                if let Some(state) = &mut this.proxy_settings {
                                    state.enabled = !state.enabled;
                                    state.saved_notice = None;
                                    state.error = None;
                                    cx.notify();
                                }
                            },
                        )),
                    ),
            )
            .child(divider())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .font_weight(FontWeight(500.))
                                    .text_color(color("--text-strong"))
                                    .child(tr("Protocol", "Протокол")),
                            )
                    .child(
                        radio_row(
                            "settings-proxy-socks5",
                            tr("SOCKS5 (TCP + UDP)", "SOCKS5 (TCP + UDP)"),
                            tr(
                                "Full support for chat, media, voice calls, and screen sharing (recommended).",
                                "Полная поддержка чата, медиа, голосовых звонков и демонстрации экрана (рекомендуется).",
                            ),
                            scheme == ProxyScheme::Socks5,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(state) = &mut this.proxy_settings {
                                state.scheme = ProxyScheme::Socks5;
                                state.saved_notice = None;
                                state.test_status = None;
                                cx.notify();
                            }
                        })),
                    )
                    .child(
                        radio_row(
                            "settings-proxy-http",
                            tr("HTTP (TCP only)", "HTTP (только TCP)"),
                            tr(
                                "Proxies chat, API, and media over HTTP CONNECT. Voice UDP requires SOCKS5.",
                                "Проксирует чат, API и медиа через HTTP CONNECT. Для голоса по UDP нужен SOCKS5.",
                            ),
                            scheme == ProxyScheme::Http,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(state) = &mut this.proxy_settings {
                                state.scheme = ProxyScheme::Http;
                                state.saved_notice = None;
                                state.test_status = None;
                                cx.notify();
                            }
                        })),
                    )
                    .when(scheme == ProxyScheme::Http, |d| {
                        static EN_NOTICE: &[(&str, bool)] = &[(
                            "HTTP proxies do not support UDP. Voice calls and Go Live will use direct UDP when direct fallback is enabled.",
                            false,
                        )];
                        static RU_NOTICE: &[(&str, bool)] = &[(
                            "HTTP-прокси не поддерживают UDP. Голосовые звонки и демонстрация экрана будут использовать прямое UDP-соединение, если включён резервный переход.",
                            false,
                        )];
                        d.child(info_notice(
                            "settings-proxy-http-notice",
                            if super::i18n::is_ru() {
                                RU_NOTICE
                            } else {
                                EN_NOTICE
                            },
                            None,
                            None,
                        ))
                    }),
            )
            .child(divider())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .font_weight(FontWeight(500.))
                                    .text_color(color("--text-strong"))
                                    .child(tr(
                                        "Fall back to direct connection",
                                        "Переключаться на прямое соединение",
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .text_color(color("--text-subtle"))
                                    .child(tr(
                                        "If the proxy is unreachable or times out, try connecting directly (useful with Zapret).",
                                        "Если прокси недоступен или превышает таймаут, пробовать подключаться напрямую (полезно при использовании Zapret).",
                                    )),
                            ),
                    )
                    .child(
                        switch_pill("settings-proxy-fallback", fallback).on_click(cx.listener(
                            |this, _, _, cx| {
                                if let Some(state) = &mut this.proxy_settings {
                                    state.fallback_to_direct = !state.fallback_to_direct;
                                    state.saved_notice = None;
                                    cx.notify();
                                }
                            },
                        )),
                    ),
            )
            .child(divider())
            .child(
                div()
                    .flex()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(field_label(tr("Host", "Хост")))
                            .child(input_box(&host, host_focused)),
                    )
                    .child(
                        div()
                            .w(px(120.))
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(field_label(tr("Port", "Порт")))
                            .child(input_box(&port, port_focused)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(field_label(tr("Username (optional)", "Логин (необязательно)")))
                            .child(input_box(&username, user_focused)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(field_label(tr("Password (optional)", "Пароль (необязательно)")))
                            .child(
                                input_box(&password, pass_focused).child(
                                    div()
                                        .id("settings-proxy-eye")
                                        .flex_none()
                                        .size(px(28.))
                                        .rounded(px(4.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .child(icon(
                                            if show_pass { "eye_slash" } else { "login_eye" },
                                            16.,
                                            "--text-strong",
                                        ))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let Some(state) = &mut this.proxy_settings {
                                                state.show_password = !state.show_password;
                                                cx.notify();
                                            }
                                        })),
                                ),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(field_label(tr("Connect Timeout (ms)", "Таймаут подключения (мс)")))
                            .child(input_box(&connect_timeout_ms, timeout_focused)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(field_label(tr(
                                "UDP Reconnect Interval (ms)",
                                "Интервал переподкл. UDP (мс)",
                            )))
                            .child(input_box(&reconnect_interval_ms, reconnect_focused)),
                    ),
            )
            .children(error.map(|err| {
                div()
                    .text_size(px(13.))
                    .text_color(color("--text-feedback-critical"))
                    .child(err)
            }))
            .children(saved_notice.map(|msg| {
                div()
                    .text_size(px(13.))
                    .text_color(color("--status-positive"))
                    .child(msg)
            }))
            .children(test_status.map(|(ok, msg)| {
                div()
                    .p(px(12.))
                    .rounded(px(8.))
                    .bg(color("--background-base-low"))
                    .border_1()
                    .border_color(if ok {
                        color("--status-positive")
                    } else {
                        color("--border-feedback-critical")
                    })
                    .text_size(px(13.))
                    .text_color(if ok {
                        color("--status-positive")
                    } else {
                        color("--text-feedback-critical")
                    })
                    .child(msg)
            }))
            .child(
                div()
                    .pt(px(4.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        pressable(
                            "settings-proxy-test",
                            if testing {
                                tr("Testing...", "Проверка...")
                            } else {
                                tr("Test Connection", "Проверить соединение")
                            },
                            ButtonKind::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            let cfg = match this.draft_proxy_settings(cx) {
                                Ok(cfg) => cfg,
                                Err(err) => {
                                    if let Some(state) = &mut this.proxy_settings {
                                        state.error = Some(err);
                                    }
                                    cx.notify();
                                    return;
                                }
                            };
                            if let Some(state) = &mut this.proxy_settings {
                                state.error = None;
                                state.testing = true;
                                state.test_status = None;
                            }
                            cx.notify();
                            let _ = this.requests.send(crate::net::Request::TestProxy(cfg));
                        })),
                    )
                    .child(
                        pressable(
                            "settings-proxy-reset",
                            tr("Reset", "Сбросить"),
                            ButtonKind::Secondary,
                        )
                            .on_click(cx.listener(|this, _, _, cx| {
                                let defaults = ProxyConfig::default();
                                crate::proxy_store::save_and_apply(defaults.clone());
                                this.proxy_settings =
                                    Some(ProxySettingsState::from_config(&defaults, cx));
                                if let Some(state) = &mut this.proxy_settings {
                                    state.saved_notice = Some(
                                        tr(
                                            "Proxy reset to Direct and applied.",
                                            "Прокси сброшен на прямое подключение и применён.",
                                        )
                                        .to_owned(),
                                    );
                                }
                                let _ = this.requests.send(crate::net::Request::ProxyChanged);
                                cx.notify();
                            })),
                    )
                    .child(div().flex_1())
                    .child(
                        pressable(
                            "settings-proxy-save",
                            tr("Save & Apply", "Сохранить и применить"),
                            ButtonKind::Primary,
                        )
                            .on_click(cx.listener(|this, _, _, cx| {
                                let cfg = match this.draft_proxy_settings(cx) {
                                    Ok(cfg) => cfg,
                                    Err(err) => {
                                        if let Some(state) = &mut this.proxy_settings {
                                            state.error = Some(err);
                                        }
                                        cx.notify();
                                        return;
                                    }
                                };
                                let summary = cfg.summary();
                                crate::proxy_store::save_and_apply(cfg);
                                let _ = this.requests.send(crate::net::Request::ProxyChanged);
                                if let Some(state) = &mut this.proxy_settings {
                                    state.error = None;
                                    state.saved_notice = Some(if is_ru() {
                                        format!(
                                            "Сохранено ({summary}). Подключения и шлюз обновлены."
                                        )
                                    } else {
                                        format!(
                                            "Saved ({summary}). Gateway and active connections updated."
                                        )
                                    });
                                }
                                cx.notify();
                            })),
                    ),
            )
            .into_any_element()]
    }
}

fn translate_validate_error(err: &'static str) -> &'static str {
    if !is_ru() {
        return err;
    }
    match err {
        "Proxy host cannot be empty" => "Укажите хост прокси",
        "Proxy host contains whitespace" => "Хост прокси не должен содержать пробелы",
        "Proxy port must be between 1 and 65535" => "Порт прокси должен быть от 1 до 65535",
        _ => err,
    }
}
