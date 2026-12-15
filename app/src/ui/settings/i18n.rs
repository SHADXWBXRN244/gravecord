//! Bilingual (EN + RU) localization helpers for Shadowcord-specific settings and UI sections.

/// Returns `true` when the active Discord interface locale is Russian.
pub(crate) fn is_ru() -> bool {
    dc_intl::locale().starts_with("ru")
}

/// Returns `ru` when Russian locale is active, otherwise `en`.
pub(crate) fn tr(en: &'static str, ru: &'static str) -> &'static str {
    if is_ru() { ru } else { en }
}

/// Translates sidebar/page labels, handling Shadowcord-only sections first and falling back to `dc_intl::tr`.
pub(crate) fn tr_label(label: &str) -> &str {
    if is_ru() {
        match label {
            "Plugins" => return "Плагины",
            "Backup & Restore" => return "Резервное копирование",
            "Themes" => return "Темы",
            "Proxy" => return "Прокси",
            "Updates" => return "Обновления",
            "Report a Bug" => return "Сообщить об ошибке",
            "Game Overlay" => return "Игровой оверлей",
            "Experiments" => return "Эксперименты",
            "Staff Only" => return "Для сотрудников",
            _ => {}
        }
    }
    dc_intl::tr(label)
}
