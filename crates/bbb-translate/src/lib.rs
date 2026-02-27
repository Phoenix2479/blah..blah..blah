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
#[cfg(feature = "onnx")]
pub use local::OnnxNllbTranslator;
pub use local::{NllbTranslator, StubTranslator};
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

    #[error("Translator not available: {0}")]
    NotAvailable(String),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_translation_new() {
        let t = Translation::new("hola".to_string(), Language::En, Language::Es);
        assert_eq!(t.text, "hola");
        assert_eq!(t.source_language, Language::En);
        assert_eq!(t.target_language, Language::Es);
        assert_eq!(t.confidence, 1.0);
        assert!(t.alternatives.is_empty());
    }

    #[test]
    fn test_nllb_language_code_known() {
        assert_eq!(nllb_language_code(&Language::En), Some("eng_Latn"));
        assert_eq!(nllb_language_code(&Language::Es), Some("spa_Latn"));
        assert_eq!(nllb_language_code(&Language::Zh), Some("zho_Hans"));
        assert_eq!(nllb_language_code(&Language::Ja), Some("jpn_Jpan"));
        assert_eq!(nllb_language_code(&Language::Ar), Some("ara_Arab"));
        assert_eq!(nllb_language_code(&Language::Ru), Some("rus_Cyrl"));
    }

    #[test]
    fn test_nllb_language_code_unknown() {
        assert_eq!(nllb_language_code(&Language::Auto), None);
        assert_eq!(nllb_language_code(&Language::Other("xx".to_string())), None);
    }

    #[test]
    fn test_nllb_all_supported_languages_have_codes() {
        let languages = vec![
            Language::En,
            Language::Es,
            Language::Fr,
            Language::De,
            Language::It,
            Language::Pt,
            Language::Ru,
            Language::Zh,
            Language::Ja,
            Language::Ko,
            Language::Ar,
            Language::Hi,
            Language::Nl,
            Language::Pl,
            Language::Tr,
            Language::Vi,
            Language::Th,
            Language::Id,
        ];
        for lang in languages {
            assert!(
                nllb_language_code(&lang).is_some(),
                "Missing NLLB code for {:?}",
                lang
            );
        }
    }

    #[tokio::test]
    async fn test_stub_translator() {
        let stub = local::StubTranslator::new("Test", "[translated]");
        assert!(stub.is_ready().await);
        assert!(stub.supports(&Language::En, &Language::Es));
        assert_eq!(stub.name(), "Test");

        let result = stub
            .translate("hello", &Language::En, &Language::Es)
            .await
            .unwrap();
        assert!(result.text.contains("[translated]"));
        assert!(result.text.contains("hello"));
    }

    #[test]
    fn test_translation_options_default() {
        let opts = TranslationOptions::default();
        assert_eq!(opts.formality, Formality::Default);
        assert!(!opts.include_alternatives);
        assert!(opts.context.is_none());
    }

    #[test]
    fn test_formality_variants() {
        assert_ne!(Formality::Formal, Formality::Informal);
        assert_ne!(Formality::Default, Formality::Formal);
    }

    #[tokio::test]
    async fn test_nllb_translator_no_model() {
        let translator = local::NllbTranslator::new(std::path::PathBuf::from("/nonexistent/path"));
        assert!(!translator.model_exists());
        let result = translator
            .translate("hello", &Language::En, &Language::Es)
            .await;
        assert!(result.is_err());
        match result.unwrap_err() {
            Error::NotAvailable(msg) => assert!(msg.contains("not downloaded")),
            other => panic!("Expected NotAvailable error, got: {:?}", other),
        }
    }

    #[tokio::test]
    async fn test_nllb_translator_not_ready_without_onnx() {
        let translator = local::NllbTranslator::with_defaults();
        // Without onnx feature, translator should never report ready
        assert!(!translator.is_ready().await);
    }

    #[test]
    fn test_nllb_supported_pairs() {
        let translator = local::NllbTranslator::with_defaults();
        assert!(translator.supports(&Language::En, &Language::Es));
        assert!(translator.supports(&Language::Ja, &Language::Fr));
        assert!(!translator.supports(&Language::En, &Language::En));
    }
}
