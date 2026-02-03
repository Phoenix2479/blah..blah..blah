//! Core types for the translation pipeline
//!
//! This crate provides the fundamental types used across the blah..blah..blah system,
//! including language codes, buffer modes, subscription tiers, and translation data structures.
//!
//! # Example
//!
//! ```
//! use bbb_types::{Language, BufferMode, SubscriptionTier};
//!
//! let lang = Language::En;
//! assert_eq!(lang.as_code(), "en");
//!
//! let mode = BufferMode::Balanced;
//! assert_eq!(mode.duration_ms(), 1500);
//! ```

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Supported languages for translation
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// Auto-detect source language
    Auto,
    /// English
    En,
    /// Spanish
    Es,
    /// French
    Fr,
    /// German
    De,
    /// Italian
    It,
    /// Portuguese
    Pt,
    /// Russian
    Ru,
    /// Chinese
    Zh,
    /// Japanese
    Ja,
    /// Korean
    Ko,
    /// Arabic
    Ar,
    /// Hindi
    Hi,
    /// Dutch
    Nl,
    /// Polish
    Pl,
    /// Turkish
    Tr,
    /// Vietnamese
    Vi,
    /// Thai
    Th,
    /// Indonesian
    Id,
    /// Other language (custom code)
    #[serde(untagged)]
    Other(String),
}

impl Language {
    /// Returns the ISO 639-1 language code
    pub fn as_code(&self) -> String {
        match self {
            Language::Auto => "auto".to_string(),
            Language::En => "en".to_string(),
            Language::Es => "es".to_string(),
            Language::Fr => "fr".to_string(),
            Language::De => "de".to_string(),
            Language::It => "it".to_string(),
            Language::Pt => "pt".to_string(),
            Language::Ru => "ru".to_string(),
            Language::Zh => "zh".to_string(),
            Language::Ja => "ja".to_string(),
            Language::Ko => "ko".to_string(),
            Language::Ar => "ar".to_string(),
            Language::Hi => "hi".to_string(),
            Language::Nl => "nl".to_string(),
            Language::Pl => "pl".to_string(),
            Language::Tr => "tr".to_string(),
            Language::Vi => "vi".to_string(),
            Language::Th => "th".to_string(),
            Language::Id => "id".to_string(),
            Language::Other(code) => code.clone(),
        }
    }

    /// Returns a human-readable display name for the language
    pub fn display_name(&self) -> String {
        match self {
            Language::Auto => "Auto-detect".to_string(),
            Language::En => "English".to_string(),
            Language::Es => "Spanish".to_string(),
            Language::Fr => "French".to_string(),
            Language::De => "German".to_string(),
            Language::It => "Italian".to_string(),
            Language::Pt => "Portuguese".to_string(),
            Language::Ru => "Russian".to_string(),
            Language::Zh => "Chinese".to_string(),
            Language::Ja => "Japanese".to_string(),
            Language::Ko => "Korean".to_string(),
            Language::Ar => "Arabic".to_string(),
            Language::Hi => "Hindi".to_string(),
            Language::Nl => "Dutch".to_string(),
            Language::Pl => "Polish".to_string(),
            Language::Tr => "Turkish".to_string(),
            Language::Vi => "Vietnamese".to_string(),
            Language::Th => "Thai".to_string(),
            Language::Id => "Indonesian".to_string(),
            Language::Other(code) => code.clone(),
        }
    }
}

impl Default for Language {
    fn default() -> Self {
        Language::Auto
    }
}

/// Output mode for translations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputMode {
    /// Display as subtitles only
    Subtitles,
    /// Output as synthesized voice only
    Voice,
    /// Both subtitles and voice
    Both,
}

impl Default for OutputMode {
    fn default() -> Self {
        OutputMode::Subtitles
    }
}

/// Buffer mode for latency/accuracy tradeoff
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BufferMode {
    /// Low latency (100ms), less accurate
    Realtime,
    /// Balanced latency (1500ms) and accuracy
    Balanced,
    /// High latency (4000ms), most accurate
    Accurate,
}

impl BufferMode {
    /// Returns the buffer duration in milliseconds
    pub fn duration_ms(&self) -> u64 {
        match self {
            BufferMode::Realtime => 100,
            BufferMode::Balanced => 1500,
            BufferMode::Accurate => 4000,
        }
    }
}

impl Default for BufferMode {
    fn default() -> Self {
        BufferMode::Balanced
    }
}

/// A completed translation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Translation {
    /// Unique identifier for this translation
    pub id: Uuid,
    /// Timestamp when the translation was completed
    pub timestamp: DateTime<Utc>,
    /// Source language
    pub source_language: Language,
    /// Target language
    pub target_language: Language,
    /// Original text before translation
    pub original_text: String,
    /// Translated text
    pub translated_text: String,
    /// Confidence score (0.0 - 1.0)
    pub confidence: f32,
    /// Duration of source audio in milliseconds
    pub audio_duration_ms: u64,
    /// Time taken to process in milliseconds
    pub processing_time_ms: u64,
}

impl Translation {
    /// Create a new translation result
    pub fn new(
        source_language: Language,
        target_language: Language,
        original_text: String,
        translated_text: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            timestamp: Utc::now(),
            source_language,
            target_language,
            original_text,
            translated_text,
            confidence: 1.0,
            audio_duration_ms: 0,
            processing_time_ms: 0,
        }
    }
}

/// Subscription tier for feature access
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionTier {
    /// Free tier with local models only
    Free,
    /// Pro tier with cloud API access
    Pro,
    /// Enterprise tier with all features
    Enterprise,
}

impl SubscriptionTier {
    /// Check if this tier includes a specific feature
    pub fn has_feature(&self, feature: Feature) -> bool {
        match (self, feature) {
            (_, Feature::LocalModels) => true,
            (SubscriptionTier::Free, Feature::CloudApis) => false,
            (_, Feature::CloudApis) => true,
            (SubscriptionTier::Free | SubscriptionTier::Pro, Feature::PrioritySupport) => false,
            (_, Feature::PrioritySupport) => true,
            (SubscriptionTier::Free | SubscriptionTier::Pro, Feature::CustomModels) => false,
            (_, Feature::CustomModels) => true,
            (SubscriptionTier::Free | SubscriptionTier::Pro, Feature::TeamCollaboration) => false,
            (_, Feature::TeamCollaboration) => true,
        }
    }
}

impl Default for SubscriptionTier {
    fn default() -> Self {
        SubscriptionTier::Free
    }
}

/// Features available in the application
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    /// Local AI models (available to all tiers)
    LocalModels,
    /// Cloud API access (Pro and Enterprise)
    CloudApis,
    /// Priority customer support (Enterprise)
    PrioritySupport,
    /// Custom model support (Enterprise)
    CustomModels,
    /// Team collaboration features (Enterprise)
    TeamCollaboration,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_as_code() {
        assert_eq!(Language::En.as_code(), "en");
        assert_eq!(Language::Es.as_code(), "es");
        assert_eq!(Language::Auto.as_code(), "auto");
    }

    #[test]
    fn test_language_display_name() {
        assert_eq!(Language::En.display_name(), "English");
        assert_eq!(Language::Auto.display_name(), "Auto-detect");
    }

    #[test]
    fn test_buffer_mode_duration() {
        assert_eq!(BufferMode::Realtime.duration_ms(), 100);
        assert_eq!(BufferMode::Balanced.duration_ms(), 1500);
        assert_eq!(BufferMode::Accurate.duration_ms(), 4000);
    }

    #[test]
    fn test_subscription_tier_has_feature() {
        assert!(SubscriptionTier::Free.has_feature(Feature::LocalModels));
        assert!(!SubscriptionTier::Free.has_feature(Feature::CloudApis));
        assert!(SubscriptionTier::Pro.has_feature(Feature::CloudApis));
        assert!(!SubscriptionTier::Pro.has_feature(Feature::PrioritySupport));
        assert!(SubscriptionTier::Enterprise.has_feature(Feature::PrioritySupport));
    }

    #[test]
    fn test_translation_new() {
        let translation = Translation::new(
            Language::En,
            Language::Es,
            "Hello".to_string(),
            "Hola".to_string(),
        );
        assert_eq!(translation.original_text, "Hello");
        assert_eq!(translation.translated_text, "Hola");
        assert_eq!(translation.confidence, 1.0);
    }

    #[test]
    fn test_language_serialization() {
        let lang = Language::En;
        let json = serde_json::to_string(&lang).unwrap();
        assert_eq!(json, "\"en\"");

        let deserialized: Language = serde_json::from_str(&json).unwrap();
        assert_eq!(lang, deserialized);
    }

    #[test]
    fn test_output_mode_default() {
        assert_eq!(OutputMode::default(), OutputMode::Subtitles);
    }
}
