//! Russian localization dictionary for built-in plugins (`assets/i18n/plugins_ru.json`), tags, and
//! Settings > Plugins chrome strings.

use std::collections::HashMap;
use std::sync::OnceLock;

use super::{Kind, ListFieldKind, PluginTag};

static RU_DICT: OnceLock<HashMap<String, String>> = OnceLock::new();

fn dict() -> &'static HashMap<String, String> {
    RU_DICT.get_or_init(|| {
        serde_json::from_str(include_str!("../../assets/i18n/plugins_ru.json"))
            .expect("valid app/assets/i18n/plugins_ru.json")
    })
}

/// Whether the active client locale is Russian.
pub(crate) fn is_ru() -> bool {
    dc_intl::locale().starts_with("ru")
}

/// Translates a static English plugin/setting string to Russian when the active locale is Russian.
pub(crate) fn tr(text: &'static str) -> &'static str {
    if text.is_empty() || !is_ru() {
        return text;
    }
    dict().get(text).map_or(text, String::as_str)
}

/// Returns the Russian translation for `text` regardless of current locale (used by dual-language search).
pub(crate) fn tr_ru(text: &str) -> Option<&'static str> {
    if text.is_empty() {
        return None;
    }
    dict().get(text).map(String::as_str)
}

/// Case-folds Unicode text and normalizes Russian `ё`/`е` for forgiving search matching.
pub(crate) fn normalize(text: &str) -> String {
    text.to_lowercase().replace('ё', "е")
}

/// Russian label for a plugin category tag.
pub(crate) fn tag_ru(tag: PluginTag) -> &'static str {
    match tag {
        PluginTag::Accessibility => "Спец. возможности",
        PluginTag::Activity => "Активность",
        PluginTag::Appearance => "Внешний вид",
        PluginTag::Chat => "Чат",
        PluginTag::Commands => "Команды",
        PluginTag::Console => "Консоль",
        PluginTag::Customisation => "Кастомизация",
        PluginTag::Developers => "Разработчикам",
        PluginTag::Emotes => "Эмодзи",
        PluginTag::Friends => "Друзья",
        PluginTag::Fun => "Развлечения",
        PluginTag::Media => "Медиа",
        PluginTag::Notifications => "Уведомления",
        PluginTag::Organisation => "Организация",
        PluginTag::Privacy => "Приватность",
        PluginTag::Reactions => "Реакции",
        PluginTag::Roles => "Роли",
        PluginTag::Servers => "Серверы",
        PluginTag::Shortcuts => "Горячие клавиши",
        PluginTag::Utility => "Утилиты",
        PluginTag::Voice => "Голос",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugins_ru_dictionary_covers_all_registry_strings() {
        let dict = dict();
        assert!(!dict.is_empty());
        let mut missing = Vec::new();
        let mut check = |s: &str| {
            if !s.is_empty() && !dict.contains_key(s) {
                missing.push(s.to_owned());
            }
        };

        for def in super::super::DEFS {
            check(def.description);
            for setting in def.settings {
                check(setting.label);
                check(setting.description);
                match setting.kind {
                    Kind::Select { options, .. } => {
                        for (opt_label, _) in options {
                            check(opt_label);
                        }
                    }
                    Kind::List { fields, .. } => {
                        for field in fields {
                            check(field.label);
                            check(field.description);
                            match field.kind {
                                ListFieldKind::Text { placeholder, .. } => check(placeholder),
                                ListFieldKind::Select { options, .. } => {
                                    for (opt_label, _) in options {
                                        check(opt_label);
                                    }
                                }
                                ListFieldKind::Switch { .. } => {}
                            }
                        }
                    }
                    Kind::Switch { .. } | Kind::Number { .. } | Kind::Text { .. } => {}
                }
            }
        }
        assert!(
            missing.is_empty(),
            "missing {} translations in app/assets/i18n/plugins_ru.json: {:?}",
            missing.len(),
            &missing[..missing.len().min(10)]
        );
    }
}
