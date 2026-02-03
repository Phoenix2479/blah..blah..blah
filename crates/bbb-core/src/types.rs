//! Core types for the translation pipeline

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Auto,
    En,
    Es,
    Fr,
    De,
    It,
    Pt,
    Ru,
    Zh,
    Ja,
    Ko,
    Ar,
    Hi,
    Nl,
    Pl,
    Tr,
    Vi,
    Th,
    Id,
    #[serde(untagged)]
    Other(String),
}

impl Language {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputMode {
    Subtitles,
    Voice,
    Both,
}

impl Default for OutputMode {
    fn default() -> Self {
        OutputMode::Subtitles
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BufferMode {
    Realtime,
    Balanced,
    Accurate,
}

impl BufferMode {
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Translation {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub source_language: Language,
    pub target_language: Language,
    pub original_text: String,
    pub translated_text: String,
    pub confidence: f32,
    pub audio_duration_ms: u64,
    pub processing_time_ms: u64,
}

impl Translation {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionTier {
    Free,
    Pro,
    Enterprise,
}

impl SubscriptionTier {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    LocalModels,
    CloudApis,
    PrioritySupport,
    CustomModels,
    TeamCollaboration,
}
