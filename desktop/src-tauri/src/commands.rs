//! Tauri command handlers

use crate::AppState;
use bbb_audio::{AudioDevice, MicrophoneSource, SystemAudioSource};
use bbb_config::{ApiKeyInfo, ApiKeyStore, ApiKeyType, Subscription};
use bbb_core::{Language, Translation};
use std::sync::Arc;
use tauri::State;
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
    let translations = pipeline.get_translations(limit.unwrap_or(50));
    Ok(translations)
}

/// Clear translations
#[tauri::command]
pub async fn clear_translations(state: State<'_, AppState>) -> Result<(), String> {
    let mut pipeline = state.pipeline.lock().await;
    pipeline.clear_translations();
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
