//! System tray menu items

use tauri::CustomMenuItem;

/// Create "Show" menu item
pub fn create_show_item() -> CustomMenuItem {
    CustomMenuItem::new("show", "Show")
}

/// Create "Start Recording" menu item
pub fn create_start_item() -> CustomMenuItem {
    CustomMenuItem::new("start", "▶ Start Recording")
}

/// Create "Stop Recording" menu item
pub fn create_stop_item() -> CustomMenuItem {
    CustomMenuItem::new("stop", "⏹ Stop Recording")
}

/// Create "Quit" menu item
pub fn create_quit_item() -> CustomMenuItem {
    CustomMenuItem::new("quit", "Quit")
}
