//! # bbb-translate
//!
//! Text translation for blah..blah..blah.
//!
//! Supports local (NLLB) and cloud (DeepL, OpenAI) translation.

use async_trait::async_trait;
use bbb_types::Language;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod deepl;
pub mod local;
pub mod openai;

pub use deepl::DeepLTranslator;
pub use local::NllbTranslator;
pub use openai::OpenAiTranslator;

/// Errors that can occur during translation
#[derive(Error, Debug)]
pub enum Error {
    #[error("Model not found: {0}")]
    ModelNotFound(String),

    #[error("Model loading failed: {0}")]
    ModelLoadFailed(String),

    #[error("Translation failed: {0}")]
    TranslationFailed(String),

    #[error("API error: {0}")]
    ApiError(String),

    #[error("Unsupported language pair: {from} -> {to}")]
    UnsupportedLanguagePair { from: String, to: String },

    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Result type for translation operations
pub type Result<T> = std::result::Result<T, Error>;

/// A translation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Translation {
    /// The translated text
    pub text: String,
    /// Source language
    pub source_language: Language,
    /// Target language
    pub target_language: Language,
    /// Confidence score (0.0 - 1.0)
    pub confidence: f32,
    /// Alternative translations
    pub alternatives: Vec<String>,
}

impl Translation {
    /// Create a simple translation result
    pub fn new(text: String, source: Language, target: Language) -> Self {
        Self {
            text,
            source_language: source,
            target_language: target,
            confidence: 1.0,
            alternatives: Vec::new(),
        }
    }
}

/// Translator trait for different implementations
#[async_trait]
pub trait Translator: Send + Sync {
    /// Translate text from source to target language
    async fn translate(&self, text: &str, from: &Language, to: &Language) -> Result<Translation>;

    /// Check if this translator supports a language pair
    fn supports(&self, from: &Language, to: &Language) -> bool;

    /// Check if the translator is ready
    async fn is_ready(&self) -> bool;

    /// Get translator name
    fn name(&self) -> &str;
}

/// Translation options
#[derive(Debug, Clone)]
pub struct TranslationOptions {
    /// Formality preference (if supported)
    pub formality: Formality,
    /// Context for better translation
    pub context: Option<String>,
    /// Whether to include alternatives
    pub include_alternatives: bool,
}

impl Default for TranslationOptions {
    fn default() -> Self {
        Self {
            formality: Formality::Default,
            context: None,
            include_alternatives: false,
        }
    }
}

/// Formality preference for translation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formality {
    Default,
    Formal,
    Informal,
}

/// Language pair mapping for NLLB
pub fn nllb_language_code(lang: &Language) -> Option<&'static str> {
    match lang {
        Language::En => Some("eng_Latn"),
        Language::Es => Some("spa_Latn"),
        Language::Fr => Some("fra_Latn"),
        Language::De => Some("deu_Latn"),
        Language::It => Some("ita_Latn"),
        Language::Pt => Some("por_Latn"),
        Language::Ru => Some("rus_Cyrl"),
        Language::Zh => Some("zho_Hans"),
        Language::Ja => Some("jpn_Jpan"),
        Language::Ko => Some("kor_Hang"),
        Language::Ar => Some("ara_Arab"),
        Language::Hi => Some("hin_Deva"),
        Language::Nl => Some("nld_Latn"),
        Language::Pl => Some("pol_Latn"),
        Language::Tr => Some("tur_Latn"),
        Language::Vi => Some("vie_Latn"),
        Language::Th => Some("tha_Thai"),
        Language::Id => Some("ind_Latn"),
        _ => None,
    }
}

use bbb_types::Language;
