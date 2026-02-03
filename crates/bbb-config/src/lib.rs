//! Configuration management for blah..blah..blah

use bbb_types::{BufferMode, Language, OutputMode, SubscriptionTier};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

pub mod api_keys;
pub mod subscription;

pub use api_keys::{ApiKeyInfo, ApiKeyStore, ApiKeyType};
pub use subscription::{Subscription, SubscriptionManager, get_subscription_plans};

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
}

impl Default for TranscriptionSettings {
    fn default() -> Self {
        Self {
            source_language: Language::Auto,
            use_local: true,
            use_openai: false,
            whisper_model: WhisperModel::Base,
            auto_detect_language: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WhisperModel {
    Tiny,
    Base,
    Small,
    Medium,
    Large,
}

impl Default for WhisperModel {
    fn default() -> Self {
        WhisperModel::Base
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationSettings {
    pub target_language: Language,
    pub use_local: bool,
    pub use_deepl: bool,
    pub use_openai: bool,
    pub buffer_mode: BufferMode,
    pub show_original: bool,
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
