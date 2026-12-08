pub mod commands;
pub mod components;
pub mod discovery;
pub mod icons;
pub mod impact;
pub mod inspector;
pub mod knowledge;
pub mod layout;
pub mod navigation;
pub mod preferences;
pub mod quick_actions;
pub mod results;
pub mod rtt_view;
pub mod scan_progress;
pub mod sidebar;
pub mod status_bar;
pub mod theme;
pub mod tokens;
pub mod toolbar;
pub mod views;
pub mod workspace;

/// Возвращает имя клавиши модификатора команд в зависимости от целевой ОС (Cmd для macOS, Ctrl для Linux/Windows).
pub fn cmd_key_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "Cmd"
    } else {
        "Ctrl"
    }
}
