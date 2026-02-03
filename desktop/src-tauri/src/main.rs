// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use bbb_config::{ApiKeyStore, ApiKeyType, AppConfig, SubscriptionManager};
use bbb_core::prelude::*;
use std::sync::Arc;
use tauri::{Manager, State, SystemTray, SystemTrayEvent, SystemTrayMenu};
use tokio::sync::Mutex;

mod commands;
mod pipeline;
mod tray;

use commands::*;
use pipeline::PipelineManager;

/// Application state
struct AppState {
    config: Arc<Mutex<AppConfig>>,
    pipeline: Arc<Mutex<PipelineManager>>,
    subscription: Arc<Mutex<SubscriptionManager>>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Load configuration
    let config = AppConfig::load().await.unwrap_or_default();
    let config = Arc::new(Mutex::new(config));

    // Initialize pipeline manager
    let pipeline = Arc::new(Mutex::new(PipelineManager::new()));

    // Initialize subscription manager
    let subscription = Arc::new(Mutex::new(SubscriptionManager::new(
        config.lock().await.subscription.clone(),
    )));

    let app_state = AppState {
        config: config.clone(),
        pipeline: pipeline.clone(),
        subscription,
    };

    // Create system tray menu
    let tray_menu = SystemTrayMenu::new()
        .add_item(tray::create_show_item())
        .add_native_item(tauri::SystemTrayMenuItem::Separator)
        .add_item(tray::create_start_item())
        .add_item(tray::create_stop_item())
        .add_native_item(tauri::SystemTrayMenuItem::Separator)
        .add_item(tray::create_quit_item());

    let system_tray = SystemTray::new().with_menu(tray_menu);

    tauri::Builder::default()
        .manage(app_state)
        .system_tray(system_tray)
        .on_system_tray_event(|app, event| match event {
            SystemTrayEvent::LeftClick {
                position: _,
                size: _,
                ..
            } => {
                let window = app.get_window("main").unwrap();
                window.show().unwrap();
                window.set_focus().unwrap();
            }
            SystemTrayEvent::MenuItemClick { id, .. } => match id.as_str() {
                "show" => {
                    let window = app.get_window("main").unwrap();
                    window.show().unwrap();
                    window.set_focus().unwrap();
                }
                "start" => {
                    // Start recording
                }
                "stop" => {
                    // Stop recording
                }
                "quit" => {
                    std::process::exit(0);
                }
                _ => {}
            },
            _ => {}
        })
        .on_window_event(|event| match event.event() {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                // Hide instead of close when clicking X
                event.window().hide().unwrap();
                api.prevent_close();
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            // Config commands
            load_config,
            save_config,
            // Pipeline commands
            start_pipeline,
            stop_pipeline,
            get_pipeline_status,
            // Audio commands
            list_audio_devices,
            select_audio_device,
            // API Key commands
            set_api_key,
            get_api_key_status,
            // Subscription commands
            get_subscription,
            start_trial,
            // Translation commands
            get_translations,
            clear_translations,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");

    Ok(())
}
