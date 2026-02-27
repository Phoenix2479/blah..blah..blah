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
        .setup(|app| {
            // Pass the app handle to the pipeline manager so it can emit events
            let state = app.state::<AppState>();
            let handle = app.handle();
            let pipeline_state = state.pipeline.clone();
            tauri::async_runtime::spawn(async move {
                let mut pm = pipeline_state.lock().await;
                pm.set_app_handle(handle);
            });
            Ok(())
        })
        .system_tray(system_tray)
        .on_system_tray_event(|app, event| match event {
            SystemTrayEvent::LeftClick {
                position: _,
                size: _,
                ..
            } => {
                if let Some(window) = app.get_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            SystemTrayEvent::MenuItemClick { id, .. } => match id.as_str() {
                "show" => {
                    if let Some(window) = app.get_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                "start" => {
                    let state = app.state::<AppState>();
                    let pipeline = state.pipeline.clone();
                    let config = state.config.clone();
                    let tray_handle = app.tray_handle();
                    tauri::async_runtime::spawn(async move {
                        let cfg = config.lock().await;
                        let source = cfg.transcription.source_language.clone();
                        let target = cfg.translation.target_language.clone();
                        let can_cloud = cfg.can_use_cloud();
                        drop(cfg);
                        let mut pm = pipeline.lock().await;
                        if let Err(e) = pm.start(source, target, can_cloud).await {
                            tracing::error!("Tray start failed: {}", e);
                        } else {
                            let _ = tray_handle.get_item("start").set_title("▶ Recording...");
                        }
                    });
                }
                "stop" => {
                    let state = app.state::<AppState>();
                    let pipeline = state.pipeline.clone();
                    let tray_handle = app.tray_handle();
                    tauri::async_runtime::spawn(async move {
                        let mut pm = pipeline.lock().await;
                        if let Err(e) = pm.stop().await {
                            tracing::error!("Tray stop failed: {}", e);
                        } else {
                            let _ = tray_handle.get_item("start").set_title("▶ Start Recording");
                        }
                    });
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
            // Model management commands
            list_models,
            download_model,
            delete_model,
            // Conversation commands
            start_conversation,
            stop_conversation,
            // GPU commands
            detect_gpu,
            get_gpu_status,
            // Accessibility commands
            register_shortcuts,
            toggle_pipeline,
            // Plugin commands
            list_plugins,
            enable_plugin,
            disable_plugin,
            // Export commands
            start_export,
            stop_export,
            // Overlay commands
            open_overlay,
            close_overlay,
            move_overlay,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");

    Ok(())
}
