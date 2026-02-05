//! Local NLLB translation

use crate::{Result, Translation, Translator};
use async_trait::async_trait;
use bbb_types::Language;
use std::path::PathBuf;

/// NLLB (No Language Left Behind) local translator
///
/// This is a placeholder implementation. In production, you would use:
/// - candle (Rust ML framework) with NLLB models
/// - ORT (ONNX Runtime) bindings
/// - Or a Python bridge to transformers
pub struct NllbTranslator {
    model_path: PathBuf,
    supported_pairs: Vec<(Language, Language)>,
}

impl NllbTranslator {
    /// Create a new NLLB translator
    pub fn new(model_path: PathBuf) -> Self {
        Self {
            model_path,
            supported_pairs: Self::default_supported_pairs(),
        }
    }

    /// Create with default path
    pub fn with_defaults() -> Self {
        let models_dir = dirs::data_dir()
            .map(|d| d.join("blah-blah-blah/models"))
            .unwrap_or_else(|| PathBuf::from("./models"));

        Self {
            model_path: models_dir.join("nllb-200-distilled-600M"),
            supported_pairs: Self::default_supported_pairs(),
        }
    }

    fn default_supported_pairs() -> Vec<(Language, Language)> {
        // NLLB supports 200 languages - this is a subset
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

        let mut pairs = Vec::new();
        for from in &languages {
            for to in &languages {
                if from != to {
                    pairs.push((from.clone(), to.clone()));
                }
            }
        }
        pairs
    }

    /// Check if model exists
    pub fn model_exists(&self) -> bool {
        self.model_path.exists()
    }
}

#[async_trait]
impl Translator for NllbTranslator {
    async fn translate(&self, text: &str, from: &Language, to: &Language) -> Result<Translation> {
        if !self.model_exists() {
            // Fallback: return original text with a warning
            // In production, this would use the actual model
            tracing::warn!("NLLB model not found, returning original text");
            return Ok(Translation::new(text.to_string(), from.clone(), to.clone()));
        }

        // Placeholder: In production, this would:
        // 1. Tokenize input text
        // 2. Run through NLLB model
        // 3. Decode output tokens
        // 4. Return translation

        // For now, return a mock translation
        let translated = format!("[{} -> {}] {}", from.as_code(), to.as_code(), text);

        Ok(Translation::new(translated, from.clone(), to.clone()))
    }

    fn supports(&self, from: &Language, to: &Language) -> bool {
        self.supported_pairs.contains(&(from.clone(), to.clone()))
    }

    async fn is_ready(&self) -> bool {
        self.model_exists()
    }

    fn name(&self) -> &str {
        "NLLB-200"
    }
}

/// Stub translator for testing
pub struct StubTranslator {
    name: String,
    prefix: String,
}

impl StubTranslator {
    /// Create a stub translator
    pub fn new(name: impl Into<String>, prefix: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            prefix: prefix.into(),
        }
    }
}

#[async_trait]
impl Translator for StubTranslator {
    async fn translate(&self, text: &str, from: &Language, to: &Language) -> Result<Translation> {
        let translated = format!(
            "{} [{}->{}] {}",
            self.prefix,
            from.as_code(),
            to.as_code(),
            text
        );
        Ok(Translation::new(translated, from.clone(), to.clone()))
    }

    fn supports(&self, _from: &Language, _to: &Language) -> bool {
        true
    }

    async fn is_ready(&self) -> bool {
        true
    }

    fn name(&self) -> &str {
        &self.name
    }
}
