//! Tauri command handlers

use crate::AppState;
use bbb_audio::{AudioDevice, MicrophoneSource, SystemAudioSource};
use bbb_config::{ApiKeyInfo, ApiKeyStore, ApiKeyType, Subscription};
use bbb_core::{Language, Translation};
use std::sync::Arc;
use tauri::{Manager, State, WindowBuilder, WindowUrl};
use tokio::sync::Mutex;

/// Load application configuration
#[tauri::command]
pub async fn load_config(state: State<'_, AppState>) -> Result<bbb_config::AppConfig, String> {
    let config = state.config.lock().await;
    Ok(config.clone())
}

/// Save application configuration
#[tauri::command]
pub async fn save_config(
    new_config: bbb_config::AppConfig,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut config = state.config.lock().await;
    *config = new_config.clone();
    
    config
        .save()
        .await
        .map_err(|e| format!("Failed to save config: {}", e))?;
    
    Ok(())
}

/// Start the translation pipeline
#[tauri::command]
pub async fn start_pipeline(
    source_lang: String,
    target_lang: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let config = state.config.lock().await;
    let mut pipeline = state.pipeline.lock().await;

    // Convert language strings
    let source = parse_language(&source_lang);
    let target = parse_language(&target_lang);

    // Check if cloud features are allowed
    let can_use_cloud = config.can_use_cloud();

    pipeline
        .start(source, target, can_use_cloud)
        .await
        .map_err(|e| format!("Failed to start pipeline: {}", e))
}

/// Stop the translation pipeline
#[tauri::command]
pub async fn stop_pipeline(state: State<'_, AppState>) -> Result<(), String> {
    let mut pipeline = state.pipeline.lock().await;
    pipeline
        .stop()
        .await
        .map_err(|e| format!("Failed to stop pipeline: {}", e))
}

/// Get pipeline status
#[tauri::command]
pub async fn get_pipeline_status(state: State<'_, AppState>) -> Result<PipelineStatus, String> {
    let pipeline = state.pipeline.lock().await;
    Ok(PipelineStatus {
        is_running: pipeline.is_running(),
        detected_language: pipeline.detected_language().map(|l| l.as_code()),
    })
}

/// List available audio devices
#[tauri::command]
pub async fn list_audio_devices() -> Result<Vec<AudioDeviceInfo>, String> {
    // Try to get system audio devices first
    let system_source = SystemAudioSource::new();
    let mic_source = MicrophoneSource::new();

    let mut devices = Vec::new();

    if let Ok(sys_devices) = system_source.list_devices().await {
        for d in sys_devices {
            devices.push(AudioDeviceInfo {
                id: d.id,
                name: d.name,
                is_input: d.is_input,
                is_output: d.is_output,
            });
        }
    }

    if let Ok(mic_devices) = mic_source.list_devices().await {
        for d in mic_devices {
            devices.push(AudioDeviceInfo {
                id: d.id,
                name: d.name,
                is_input: d.is_input,
                is_output: d.is_output,
            });
        }
    }

    Ok(devices)
}

/// Select audio device
#[tauri::command]
pub async fn select_audio_device(
    device_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut config = state.config.lock().await;
    config.audio.device_id = Some(device_id);
    Ok(())
}

/// Set API key securely
#[tauri::command]
pub async fn set_api_key(key_type: String, api_key: String) -> Result<(), String> {
    let key_type = match key_type.as_str() {
        "openai" => ApiKeyType::OpenAI,
        "deepl" => ApiKeyType::DeepL,
        "elevenlabs" => ApiKeyType::ElevenLabs,
        _ => return Err(format!("Unknown API key type: {}", key_type)),
    };

    ApiKeyStore::set(key_type, &api_key).map_err(|e| e.to_string())
}

/// Get API key status (not the actual keys)
#[tauri::command]
pub async fn get_api_key_status() -> Result<Vec<ApiKeyInfo>, String> {
    Ok(ApiKeyInfo::all())
}

/// Get current subscription
#[tauri::command]
pub async fn get_subscription(state: State<'_, AppState>) -> Result<Subscription, String> {
    let config = state.config.lock().await;
    Ok(config.subscription.clone())
}

/// Start trial
#[tauri::command]
pub async fn start_trial(state: State<'_, AppState>) -> Result<Subscription, String> {
    let mut subscription = state.subscription.lock().await;
    subscription.start_trial(7);
    
    let mut config = state.config.lock().await;
    config.subscription = subscription.subscription().clone();
    config.save().await.map_err(|e| e.to_string())?;
    
    Ok(subscription.subscription().clone())
}

/// Get recent translations
#[tauri::command]
pub async fn get_translations(
    limit: Option<usize>,
    state: State<'_, AppState>,
) -> Result<Vec<Translation>, String> {
    let pipeline = state.pipeline.lock().await;
    let translations = pipeline.get_translations(limit.unwrap_or(50)).await;
    Ok(translations)
}

/// Clear translations
#[tauri::command]
pub async fn clear_translations(state: State<'_, AppState>) -> Result<(), String> {
    let mut pipeline = state.pipeline.lock().await;
    pipeline.clear_translations().await;
    Ok(())
}

/// Parse language from string
fn parse_language(code: &str) -> Language {
    match code {
        "auto" => Language::Auto,
        "en" => Language::En,
        "es" => Language::Es,
        "fr" => Language::Fr,
        "de" => Language::De,
        "it" => Language::It,
        "pt" => Language::Pt,
        "ru" => Language::Ru,
        "zh" => Language::Zh,
        "ja" => Language::Ja,
        "ko" => Language::Ko,
        "ar" => Language::Ar,
        "hi" => Language::Hi,
        "nl" => Language::Nl,
        "pl" => Language::Pl,
        "tr" => Language::Tr,
        "vi" => Language::Vi,
        "th" => Language::Th,
        "id" => Language::Id,
        _ => Language::Other(code.to_string()),
    }
}

/// Pipeline status response
#[derive(serde::Serialize)]
pub struct PipelineStatus {
    is_running: bool,
    detected_language: Option<String>,
}

/// Audio device info for frontend
#[derive(serde::Serialize)]
pub struct AudioDeviceInfo {
    id: String,
    name: String,
    is_input: bool,
    is_output: bool,
}

// ── Model Management Commands ──────────────────────────────

/// List all available models with download status
#[tauri::command]
pub async fn list_models() -> Result<Vec<ModelInfoResponse>, String> {
    let manager = bbb_models::ModelManager::new();
    let models = manager.list_models().await;

    Ok(models
        .into_iter()
        .map(|m| ModelInfoResponse {
            id: m.id,
            name: m.name,
            description: m.description,
            model_type: format!("{:?}", m.model_type),
            size_bytes: m.size_bytes,
            is_downloaded: m.local_path.is_some(),
            quantization: format!("{}", m.quantization),
        })
        .collect())
}

/// Download a model by ID
#[tauri::command]
pub async fn download_model(
    model_id: String,
    app_handle: tauri::AppHandle,
) -> Result<(), String> {
    let manager = bbb_models::ModelManager::new();
    let handle = app_handle.clone();

    manager
        .download(&model_id, move |downloaded, total| {
            let _ = handle.emit_all(
                "model-download-progress",
                serde_json::json!({
                    "model_id": model_id.clone(),
                    "downloaded": downloaded,
                    "total": total,
                }),
            );
        })
        .await
        .map_err(|e| format!("Download failed: {}", e))?;

    Ok(())
}

/// Delete a downloaded model
#[tauri::command]
pub async fn delete_model(model_id: String) -> Result<(), String> {
    let manager = bbb_models::ModelManager::new();
    let path = manager
        .get_model_path(&model_id)
        .ok_or_else(|| "Model not found locally".to_string())?;

    tokio::fs::remove_file(&path)
        .await
        .map_err(|e| format!("Failed to delete: {}", e))?;

    Ok(())
}

/// Model info for frontend display
#[derive(serde::Serialize)]
pub struct ModelInfoResponse {
    id: String,
    name: String,
    description: String,
    model_type: String,
    size_bytes: u64,
    is_downloaded: bool,
    quantization: String,
}

// ── Conversation Mode Commands ──────────────────────────────

/// Start conversation mode
#[tauri::command]
pub async fn start_conversation(
    language_a: String,
    language_b: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let config = state.config.lock().await;
    let mut pipeline = state.pipeline.lock().await;

    let lang_a = parse_language(&language_a);
    let lang_b = parse_language(&language_b);
    let can_use_cloud = config.can_use_cloud();

    pipeline
        .start_conversation(lang_a, lang_b, can_use_cloud)
        .await
        .map_err(|e| format!("Failed to start conversation: {}", e))
}

/// Stop conversation mode
#[tauri::command]
pub async fn stop_conversation(state: State<'_, AppState>) -> Result<(), String> {
    let mut pipeline = state.pipeline.lock().await;
    pipeline
        .stop_conversation()
        .await
        .map_err(|e| format!("Failed to stop conversation: {}", e))
}

// ── GPU Commands ──────────────────────────────

/// Detect available GPU providers
#[tauri::command]
pub async fn detect_gpu() -> Result<GpuStatusResponse, String> {
    let gpu = bbb_core::gpu::GpuManager::detect();
    let info = gpu.info();
    Ok(GpuStatusResponse {
        available_providers: info.available_providers.clone(),
        recommended_provider: info.recommended_provider.clone(),
        gpu_name: info.gpu_name.clone(),
        vram_mb: info.vram_mb,
    })
}

/// Get GPU status
#[tauri::command]
pub async fn get_gpu_status() -> Result<GpuStatusResponse, String> {
    detect_gpu().await
}

#[derive(serde::Serialize)]
pub struct GpuStatusResponse {
    available_providers: Vec<String>,
    recommended_provider: String,
    gpu_name: Option<String>,
    vram_mb: Option<u64>,
}

// ── Accessibility Commands ──────────────────────────────

/// Register global keyboard shortcuts
#[tauri::command]
pub async fn register_shortcuts(state: State<'_, AppState>) -> Result<(), String> {
    // Shortcuts are registered via GlobalShortcutManager in main.rs setup
    Ok(())
}

/// Toggle pipeline (for global shortcut)
#[tauri::command]
pub async fn toggle_pipeline(
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let config = state.config.lock().await;
    let mut pipeline = state.pipeline.lock().await;

    if pipeline.is_running() {
        pipeline.stop().await.map_err(|e| e.to_string())?;
        Ok(false)
    } else {
        let source = config.transcription.source_language.clone();
        let target = config.translation.target_language.clone();
        let can_cloud = config.can_use_cloud();
        drop(config);
        pipeline
            .start(source, target, can_cloud)
            .await
            .map_err(|e| e.to_string())?;
        Ok(true)
    }
}

// ── Plugin Commands ──────────────────────────────

/// List available plugins
#[tauri::command]
pub async fn list_plugins() -> Result<Vec<PluginInfoResponse>, String> {
    // Return built-in plugins info
    Ok(vec![
        PluginInfoResponse {
            name: "profanity-filter".to_string(),
            version: "1.0.0".to_string(),
            description: "Filters profanity from transcriptions and translations".to_string(),
            is_enabled: false,
            is_builtin: true,
        },
        PluginInfoResponse {
            name: "terminology-override".to_string(),
            version: "1.0.0".to_string(),
            description: "Custom term replacements in translations".to_string(),
            is_enabled: false,
            is_builtin: true,
        },
        PluginInfoResponse {
            name: "srt-export".to_string(),
            version: "1.0.0".to_string(),
            description: "Export translations to SRT subtitle files".to_string(),
            is_enabled: false,
            is_builtin: true,
        },
        PluginInfoResponse {
            name: "webvtt-export".to_string(),
            version: "1.0.0".to_string(),
            description: "Export translations to WebVTT subtitle files".to_string(),
            is_enabled: false,
            is_builtin: true,
        },
        PluginInfoResponse {
            name: "websocket-broadcaster".to_string(),
            version: "1.0.0".to_string(),
            description: "Stream translations over WebSocket".to_string(),
            is_enabled: false,
            is_builtin: true,
        },
    ])
}

/// Enable a plugin
#[tauri::command]
pub async fn enable_plugin(
    plugin_name: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut config = state.config.lock().await;
    if !config.plugins.enabled_plugins.contains(&plugin_name) {
        config.plugins.enabled_plugins.push(plugin_name);
    }
    Ok(())
}

/// Disable a plugin
#[tauri::command]
pub async fn disable_plugin(
    plugin_name: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut config = state.config.lock().await;
    config.plugins.enabled_plugins.retain(|p| p != &plugin_name);
    Ok(())
}

#[derive(serde::Serialize)]
pub struct PluginInfoResponse {
    name: String,
    version: String,
    description: String,
    is_enabled: bool,
    is_builtin: bool,
}

// ── Export Commands ──────────────────────────────

/// Start subtitle export
#[tauri::command]
pub async fn start_export(
    format: String,
    output_path: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut config = state.config.lock().await;
    match format.as_str() {
        "srt" => {
            config.export.srt_enabled = true;
            if let Some(path) = output_path {
                config.export.srt_output_dir = Some(path);
            }
        }
        "webvtt" => {
            config.export.webvtt_enabled = true;
        }
        "websocket" => {
            config.export.websocket_enabled = true;
        }
        _ => return Err(format!("Unknown export format: {}", format)),
    }
    Ok(())
}

/// Stop subtitle export
#[tauri::command]
pub async fn stop_export(
    format: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut config = state.config.lock().await;
    match format.as_str() {
        "srt" => config.export.srt_enabled = false,
        "webvtt" => config.export.webvtt_enabled = false,
        "websocket" => config.export.websocket_enabled = false,
        _ => return Err(format!("Unknown export format: {}", format)),
    }
    Ok(())
}

// ── Floating Overlay Commands ──────────────────────────────

/// Open the floating subtitle overlay window
#[tauri::command]
pub async fn open_overlay(app_handle: tauri::AppHandle) -> Result<(), String> {
    if app_handle.get_window("overlay").is_some() {
        return Ok(());
    }

    WindowBuilder::new(
        &app_handle,
        "overlay",
        WindowUrl::App("overlay.html".into()),
    )
    .title("blah..blah..blah Subtitles")
    .inner_size(600.0, 120.0)
    .min_inner_size(300.0, 60.0)
    .always_on_top(true)
    .transparent(true)
    .decorations(false)
    .resizable(true)
    .skip_taskbar(true)
    .center()
    .build()
    .map_err(|e| format!("Failed to create overlay window: {}", e))?;

    Ok(())
}

/// Close the floating subtitle overlay window
#[tauri::command]
pub async fn close_overlay(app_handle: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app_handle.get_window("overlay") {
        window.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Move the overlay window to a specific position
#[tauri::command]
pub async fn move_overlay(
    x: f64,
    y: f64,
    app_handle: tauri::AppHandle,
) -> Result<(), String> {
    if let Some(window) = app_handle.get_window("overlay") {
        window
            .set_position(tauri::Position::Physical(tauri::PhysicalPosition {
                x: x as i32,
                y: y as i32,
            }))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
