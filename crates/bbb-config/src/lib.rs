//! Configuration management for blah..blah..blah

use bbb_types::{BufferMode, Language, OutputMode, SubscriptionTier};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

pub mod api_keys;
pub mod subscription;

pub use api_keys::{ApiKeyInfo, ApiKeyStore, ApiKeyType};
pub use subscription::{get_subscription_plans, Subscription, SubscriptionManager};

#[derive(Error, Debug)]
pub enum Error {
    #[error("Failed to load config: {0}")]
    LoadError(String),
    #[error("Failed to save config: {0}")]
    SaveError(String),
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Keyring error: {0}")]
    Keyring(String),
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub version: String,
    pub general: GeneralSettings,
    pub audio: AudioSettings,
    pub transcription: TranscriptionSettings,
    pub translation: TranslationSettings,
    pub tts: TtsSettings,
    pub ui: UiSettings,
    pub subscription: Subscription,
    #[serde(default)]
    pub conversation: ConversationSettings,
    #[serde(default)]
    pub gpu: GpuSettings,
    #[serde(default)]
    pub accessibility: AccessibilitySettings,
    #[serde(default)]
    pub plugins: PluginSettings,
    #[serde(default)]
    pub export: ExportSettings,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").to_string(),
            general: GeneralSettings::default(),
            audio: AudioSettings::default(),
            transcription: TranscriptionSettings::default(),
            translation: TranslationSettings::default(),
            tts: TtsSettings::default(),
            ui: UiSettings::default(),
            subscription: Subscription::default(),
            conversation: ConversationSettings::default(),
            gpu: GpuSettings::default(),
            accessibility: AccessibilitySettings::default(),
            plugins: PluginSettings::default(),
            export: ExportSettings::default(),
        }
    }
}

impl AppConfig {
    pub async fn load() -> Result<Self> {
        let config_path = Self::config_path()?;

        if !config_path.exists() {
            let default = Self::default();
            default.save().await?;
            return Ok(default);
        }

        let content = tokio::fs::read_to_string(&config_path).await?;
        let config: Self = serde_json::from_str(&content)?;

        Ok(config)
    }

    pub async fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;

        if let Some(parent) = config_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let content = serde_json::to_string_pretty(self)?;
        tokio::fs::write(&config_path, content).await?;

        Ok(())
    }

    pub fn config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| Error::LoadError("Could not find config directory".to_string()))?;

        Ok(config_dir.join("blah-blah-blah/config.json"))
    }

    pub fn can_use_cloud(&self) -> bool {
        self.subscription.tier != SubscriptionTier::Free || self.subscription.trial_active
    }

    pub fn has_feature(&self, feature: bbb_types::Feature) -> bool {
        self.subscription.tier.has_feature(feature)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralSettings {
    pub start_on_boot: bool,
    pub minimize_to_tray: bool,
    pub show_notifications: bool,
    pub telemetry_enabled: bool,
    pub ui_language: String,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            start_on_boot: false,
            minimize_to_tray: true,
            show_notifications: true,
            telemetry_enabled: false,
            ui_language: "en".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioSettings {
    pub device_id: Option<String>,
    pub capture_system_audio: bool,
    pub sample_rate: u32,
    pub buffer_ms: u64,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            device_id: None,
            capture_system_audio: true,
            sample_rate: 16000,
            buffer_ms: 100,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionSettings {
    pub source_language: Language,
    pub use_local: bool,
    pub use_openai: bool,
    pub whisper_model: WhisperModel,
    pub auto_detect_language: bool,
    #[serde(default)]
    pub use_vad: bool,
    #[serde(default)]
    pub model_quality: ModelQualityPreference,
}

impl Default for TranscriptionSettings {
    fn default() -> Self {
        Self {
            source_language: Language::Auto,
            use_local: true,
            use_openai: false,
            whisper_model: WhisperModel::Base,
            auto_detect_language: true,
            use_vad: false,
            model_quality: ModelQualityPreference::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WhisperModel {
    Tiny,
    #[default]
    Base,
    Small,
    Medium,
    Large,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationSettings {
    pub target_language: Language,
    pub use_local: bool,
    pub use_deepl: bool,
    pub use_openai: bool,
    pub buffer_mode: BufferMode,
    pub show_original: bool,
    #[serde(default)]
    pub model_quality: ModelQualityPreference,
}

impl Default for TranslationSettings {
    fn default() -> Self {
        Self {
            target_language: Language::En,
            use_local: true,
            use_deepl: false,
            use_openai: false,
            buffer_mode: BufferMode::Balanced,
            show_original: true,
            model_quality: ModelQualityPreference::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtsSettings {
    pub enabled: bool,
    pub voice_id: Option<String>,
    pub use_local: bool,
    pub use_elevenlabs: bool,
    pub speech_rate: f32,
    pub output_mode: OutputMode,
}

impl Default for TtsSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            voice_id: None,
            use_local: true,
            use_elevenlabs: false,
            speech_rate: 1.0,
            output_mode: OutputMode::Subtitles,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiSettings {
    pub subtitle_font_size: u32,
    pub subtitle_opacity: u32,
    pub subtitle_position: SubtitlePosition,
    pub theme: Theme,
    pub window_position: Option<(i32, i32)>,
    pub window_size: Option<(u32, u32)>,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            subtitle_font_size: 24,
            subtitle_opacity: 80,
            subtitle_position: SubtitlePosition::Bottom,
            theme: Theme::System,
            window_position: None,
            window_size: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SubtitlePosition {
    Top,
    Bottom,
    Custom,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    System,
}

// ── Conversation Settings ──────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationSettings {
    pub speaker_a_device: Option<String>,
    pub speaker_b_device: Option<String>,
    pub language_a: Language,
    pub language_b: Language,
    pub use_vad: bool,
}

impl Default for ConversationSettings {
    fn default() -> Self {
        Self {
            speaker_a_device: None,
            speaker_b_device: None,
            language_a: Language::En,
            language_b: Language::Es,
            use_vad: true,
        }
    }
}

// ── GPU Settings ──────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuSettings {
    pub enabled: bool,
    pub preferred_provider: String,
}

impl Default for GpuSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            preferred_provider: "auto".to_string(),
        }
    }
}

// ── Accessibility Settings ──────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessibilitySettings {
    pub high_contrast: bool,
    pub large_text: bool,
    pub deaf_hoh_mode: bool,
    pub font_scale: f32,
    pub shortcuts: Vec<ShortcutBinding>,
}

impl Default for AccessibilitySettings {
    fn default() -> Self {
        Self {
            high_contrast: false,
            large_text: false,
            deaf_hoh_mode: false,
            font_scale: 1.0,
            shortcuts: default_shortcuts(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutBinding {
    pub action: String,
    pub keys: String,
    pub description: String,
}

fn default_shortcuts() -> Vec<ShortcutBinding> {
    vec![
        ShortcutBinding {
            action: "toggle_recording".to_string(),
            keys: "CmdOrCtrl+Shift+R".to_string(),
            description: "Start/stop recording".to_string(),
        },
        ShortcutBinding {
            action: "toggle_mute".to_string(),
            keys: "CmdOrCtrl+Shift+M".to_string(),
            description: "Mute/unmute microphone".to_string(),
        },
        ShortcutBinding {
            action: "swap_languages".to_string(),
            keys: "CmdOrCtrl+Shift+L".to_string(),
            description: "Swap source and target languages".to_string(),
        },
        ShortcutBinding {
            action: "open_settings".to_string(),
            keys: "CmdOrCtrl+,".to_string(),
            description: "Open settings".to_string(),
        },
    ]
}

// ── Plugin Settings ──────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PluginSettings {
    pub enabled_plugins: Vec<String>,
    pub plugin_dirs: Vec<String>,
}

// ── Export Settings ──────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportSettings {
    pub srt_enabled: bool,
    pub srt_output_dir: Option<String>,
    pub webvtt_enabled: bool,
    pub websocket_enabled: bool,
    pub websocket_port: u16,
}

impl Default for ExportSettings {
    fn default() -> Self {
        Self {
            srt_enabled: false,
            srt_output_dir: None,
            webvtt_enabled: false,
            websocket_enabled: false,
            websocket_port: 9090,
        }
    }
}

// ── Model Quantization Preference ──────────────────────────────

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ModelQualityPreference {
    /// Prefer speed (INT8/INT4 quantized models)
    Speed,
    /// Balanced (FP16 where available)
    #[default]
    Balanced,
    /// Prefer quality (FP32 models)
    Quality,
}

#[cfg(test)]
mod tests {
    use super::*;
    use bbb_types::{Feature, SubscriptionTier};

    #[test]
    fn test_app_config_default() {
        let config = AppConfig::default();
        assert!(!config.general.start_on_boot);
        assert_eq!(config.audio.sample_rate, 16000);
        assert_eq!(config.transcription.whisper_model, WhisperModel::Base);
        assert_eq!(config.translation.buffer_mode, BufferMode::Balanced);
        assert!(!config.tts.enabled);
        assert_eq!(config.ui.theme, Theme::System);
    }

    #[test]
    fn test_config_serialization_roundtrip() {
        let config = AppConfig::default();
        let json = serde_json::to_string(&config).unwrap();
        let deserialized: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(
            deserialized.general.minimize_to_tray,
            config.general.minimize_to_tray
        );
        assert_eq!(deserialized.audio.sample_rate, config.audio.sample_rate);
        assert_eq!(
            deserialized.ui.subtitle_font_size,
            config.ui.subtitle_font_size
        );
    }

    #[test]
    fn test_can_use_cloud_free() {
        let config = AppConfig::default();
        assert!(!config.can_use_cloud());
    }

    #[test]
    fn test_can_use_cloud_trial() {
        let mut config = AppConfig::default();
        config.subscription.trial_active = true;
        assert!(config.can_use_cloud());
    }

    #[test]
    fn test_has_feature() {
        let mut config = AppConfig::default();
        assert!(config.has_feature(Feature::LocalModels));
        assert!(!config.has_feature(Feature::CloudApis));

        config.subscription.tier = SubscriptionTier::Pro;
        assert!(config.has_feature(Feature::CloudApis));
    }

    #[test]
    fn test_config_path() {
        let path = AppConfig::config_path().unwrap();
        assert!(path.to_string_lossy().contains("blah-blah-blah"));
        assert!(path.to_string_lossy().ends_with("config.json"));
    }

    #[tokio::test]
    async fn test_config_save_load_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let config_path = dir.path().join("config.json");

        let config = AppConfig::default();
        let json = serde_json::to_string_pretty(&config).unwrap();
        tokio::fs::write(&config_path, &json).await.unwrap();

        let loaded: AppConfig =
            serde_json::from_str(&tokio::fs::read_to_string(&config_path).await.unwrap()).unwrap();
        assert_eq!(loaded.general.ui_language, "en");
    }

    #[test]
    fn test_whisper_model_variants() {
        assert_eq!(WhisperModel::default(), WhisperModel::Base);
    }

    #[test]
    fn test_subtitle_position_serialization() {
        let json = serde_json::to_string(&SubtitlePosition::Bottom).unwrap();
        assert_eq!(json, "\"bottom\"");
        let deserialized: SubtitlePosition = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, SubtitlePosition::Bottom);
    }
}
