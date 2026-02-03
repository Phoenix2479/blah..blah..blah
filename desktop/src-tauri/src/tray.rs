//! System tray menu items

use tauri::SystemTrayMenuItem;

/// Create "Show" menu item
pub fn create_show_item() -> tauri::SystemTrayMenuItem {
    tauri::CustomMenuItem::new("show", "Show").into()
}

/// Create "Start Recording" menu item
pub fn create_start_item() -> tauri::SystemTrayMenuItem {
    tauri::CustomMenuItem::new("start", "▶ Start Recording").into()
}

/// Create "Stop Recording" menu item
pub fn create_stop_item() -> tauri::SystemTrayMenuItem {
    tauri::CustomMenuItem::new("stop", "⏹ Stop Recording").into()
}

/// Create "Quit" menu item
pub fn create_quit_item() -> tauri::SystemTrayMenuItem {
    tauri::CustomMenuItem::new("quit", "Quit").into()
}
