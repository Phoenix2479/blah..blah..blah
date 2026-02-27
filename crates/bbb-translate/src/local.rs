//! Local NLLB translation
//!
//! When compiled with the `onnx` feature, uses ONNX Runtime (`ort`) to run
//! the NLLB-200-distilled-600M model locally. Without the feature, falls back
//! to a mock implementation that prefixes text with language codes.

use crate::{Result, Translation, Translator};
use async_trait::async_trait;
use bbb_types::Language;
use std::path::PathBuf;

// ────────────────────────────────────────────────────────
// Real NLLB inference via ONNX Runtime (feature-gated)
// ────────────────────────────────────────────────────────
#[cfg(feature = "onnx")]
mod onnx_nllb {
    use super::*;
    use ort::session::Session;
    use ort::value::Tensor;
    use std::sync::Arc;
    use tokio::sync::Mutex;

    /// NLLB translator using ONNX Runtime
    pub struct OnnxNllbTranslator {
        encoder_session: Arc<Mutex<Session>>,
        decoder_session: Arc<Mutex<Session>>,
        tokenizer: Arc<tokenizers::Tokenizer>,
        #[allow(dead_code)]
        model_dir: PathBuf,
    }

    impl OnnxNllbTranslator {
        /// Load NLLB ONNX model from a directory containing:
        ///   - encoder_model.onnx
        ///   - decoder_model.onnx (or decoder_model_merged.onnx)
        ///   - tokenizer.json
        pub fn load(model_dir: PathBuf) -> crate::Result<Self> {
            let encoder_path = model_dir.join("encoder_model.onnx");
            let decoder_path = if model_dir.join("decoder_model_merged.onnx").exists() {
                model_dir.join("decoder_model_merged.onnx")
            } else {
                model_dir.join("decoder_model.onnx")
            };
            let tokenizer_path = model_dir.join("tokenizer.json");

            if !encoder_path.exists() {
                return Err(crate::Error::ModelNotFound(format!(
                    "Encoder not found: {}",
                    encoder_path.display()
                )));
            }
            if !decoder_path.exists() {
                return Err(crate::Error::ModelNotFound(format!(
                    "Decoder not found: {}",
                    decoder_path.display()
                )));
            }
            if !tokenizer_path.exists() {
                return Err(crate::Error::ModelNotFound(format!(
                    "Tokenizer not found: {}",
                    tokenizer_path.display()
                )));
            }

            tracing::info!("Loading NLLB encoder from {}", encoder_path.display());
            let encoder_session = Session::builder()
                .and_then(|b| b.with_intra_threads(4))
                .and_then(|b| b.commit_from_file(&encoder_path))
                .map_err(|e| {
                    crate::Error::ModelLoadFailed(format!("Encoder load failed: {}", e))
                })?;

            tracing::info!("Loading NLLB decoder from {}", decoder_path.display());
            let decoder_session = Session::builder()
                .and_then(|b| b.with_intra_threads(4))
                .and_then(|b| b.commit_from_file(&decoder_path))
                .map_err(|e| {
                    crate::Error::ModelLoadFailed(format!("Decoder load failed: {}", e))
                })?;

            tracing::info!("Loading tokenizer from {}", tokenizer_path.display());
            let tokenizer = tokenizers::Tokenizer::from_file(&tokenizer_path).map_err(|e| {
                crate::Error::ModelLoadFailed(format!("Tokenizer load failed: {}", e))
            })?;

            Ok(Self {
                encoder_session: Arc::new(Mutex::new(encoder_session)),
                decoder_session: Arc::new(Mutex::new(decoder_session)),
                tokenizer: Arc::new(tokenizer),
                model_dir,
            })
        }

        /// Tokenize input text with source language token prepended
        fn tokenize(&self, text: &str, source_lang: &str) -> Vec<i64> {
            let input = format!("{} {}", source_lang, text);
            let encoding = self
                .tokenizer
                .encode(input, true)
                .unwrap_or_else(|_| self.tokenizer.encode(text, true).unwrap());
            encoding.get_ids().iter().map(|&id| id as i64).collect()
        }

        /// Decode output token IDs to text
        fn decode(&self, token_ids: &[u32]) -> String {
            self.tokenizer
                .decode(token_ids, true)
                .unwrap_or_default()
                .trim()
                .to_string()
        }

        /// Extract logits from decoder output and return argmax token
        fn argmax_last_position(
            output: &ort::value::DynValue,
        ) -> std::result::Result<u32, crate::Error> {
            let (shape, data) = output
                .try_extract_tensor::<f32>()
                .map_err(|e| crate::Error::TranslationFailed(e.to_string()))?;
            // shape: [batch=1, seq_len, vocab_size]
            let vocab_size = shape[2] as usize;
            let seq_len = shape[1] as usize;
            let last_offset = (seq_len - 1) * vocab_size;
            let last_logits = &data[last_offset..last_offset + vocab_size];
            Ok(last_logits
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
                .map(|(idx, _)| idx as u32)
                .unwrap_or(2))
        }
    }

    #[async_trait]
    impl Translator for OnnxNllbTranslator {
        async fn translate(
            &self,
            text: &str,
            from: &Language,
            to: &Language,
        ) -> Result<Translation> {
            let source_code = crate::nllb_language_code(from).ok_or_else(|| {
                crate::Error::UnsupportedLanguagePair {
                    from: from.as_code(),
                    to: to.as_code(),
                }
            })?;
            let target_code = crate::nllb_language_code(to).ok_or_else(|| {
                crate::Error::UnsupportedLanguagePair {
                    from: from.as_code(),
                    to: to.as_code(),
                }
            })?;

            // Tokenize input
            let input_ids = self.tokenize(text, source_code);
            let seq_len = input_ids.len();
            let attention_mask: Vec<i64> = vec![1i64; seq_len];

            // Create input tensors (ort v2 tuple form: (shape, data))
            let ids_tensor = Tensor::from_array(([1usize, seq_len], input_ids.into_boxed_slice()))
                .map_err(|e| crate::Error::TranslationFailed(format!("Input tensor: {}", e)))?;

            let attn_tensor =
                Tensor::from_array(([1usize, seq_len], attention_mask.into_boxed_slice()))
                    .map_err(|e| {
                        crate::Error::TranslationFailed(format!("Attention tensor: {}", e))
                    })?;

            // Run encoder and extract hidden states before releasing lock
            let (enc_shape_usize, enc_data_owned) = {
                let mut encoder = self.encoder_session.lock().await;
                let encoder_outputs =
                    encoder
                        .run(ort::inputs![ids_tensor, attn_tensor])
                        .map_err(|e| {
                            crate::Error::TranslationFailed(format!("Encoder run failed: {}", e))
                        })?;
                let (enc_shape, enc_data) = encoder_outputs[0]
                    .try_extract_tensor::<f32>()
                    .map_err(|e| crate::Error::TranslationFailed(e.to_string()))?;
                let shape: Vec<usize> = enc_shape.iter().map(|&s| s as usize).collect();
                let data: Vec<f32> = enc_data.to_vec();
                (shape, data)
            };

            // Get target language BOS token ID for forced decoding
            let target_bos_id = self.tokenizer.token_to_id(target_code).unwrap_or(2) as i64;

            // Greedy decoding with decoder
            let mut decoder = self.decoder_session.lock().await;
            let max_length = (seq_len * 2).min(512);
            let mut generated_ids: Vec<u32> = vec![target_bos_id as u32];

            for _step in 0..max_length {
                let dec_input: Vec<i64> = generated_ids.iter().map(|&id| id as i64).collect();
                let dec_len = dec_input.len();

                let dec_tensor =
                    Tensor::from_array(([1usize, dec_len], dec_input.into_boxed_slice())).map_err(
                        |e| crate::Error::TranslationFailed(format!("Decoder input: {}", e)),
                    )?;

                let enc_tensor = Tensor::from_array((
                    enc_shape_usize.clone(),
                    enc_data_owned.clone().into_boxed_slice(),
                ))
                .map_err(|e| {
                    crate::Error::TranslationFailed(format!("Encoder hidden states: {}", e))
                })?;

                let decoder_outputs = decoder
                    .run(ort::inputs![
                        "input_ids" => dec_tensor,
                        "encoder_hidden_states" => enc_tensor
                    ])
                    .map_err(|e| {
                        crate::Error::TranslationFailed(format!("Decoder run failed: {}", e))
                    })?;

                let next_token = Self::argmax_last_position(&decoder_outputs[0])?;

                if next_token == 2 {
                    break;
                }
                generated_ids.push(next_token);
            }
            drop(decoder);

            let translated_text = self.decode(&generated_ids);
            Ok(Translation::new(translated_text, from.clone(), to.clone()))
        }

        fn supports(&self, from: &Language, to: &Language) -> bool {
            crate::nllb_language_code(from).is_some() && crate::nllb_language_code(to).is_some()
        }

        async fn is_ready(&self) -> bool {
            true
        }

        fn name(&self) -> &str {
            "NLLB-200 (ONNX)"
        }
    }
}

#[cfg(feature = "onnx")]
pub use onnx_nllb::OnnxNllbTranslator;

// ────────────────────────────────────────────────────────
// Mock/fallback NllbTranslator (always available)
// ────────────────────────────────────────────────────────

/// NLLB (No Language Left Behind) local translator
///
/// Without the `onnx` feature, this returns a placeholder translation.
/// With the `onnx` feature, use `OnnxNllbTranslator` for real inference.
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

    /// Try to load as real ONNX translator (requires `onnx` feature)
    #[cfg(feature = "onnx")]
    pub fn try_load_onnx(&self) -> crate::Result<OnnxNllbTranslator> {
        OnnxNllbTranslator::load(self.model_path.clone())
    }
}

#[async_trait]
impl Translator for NllbTranslator {
    async fn translate(
        &self,
        _text: &str,
        _from: &Language,
        _to: &Language,
    ) -> Result<Translation> {
        if !self.model_exists() {
            return Err(crate::Error::NotAvailable(
                "NLLB model not downloaded. Go to Settings > Models to download it.".to_string(),
            ));
        }

        // Model files exist but we don't have the onnx feature compiled in
        Err(crate::Error::NotAvailable(
            "Compiled without ONNX support. Use cloud translation or rebuild with --features onnx."
                .to_string(),
        ))
    }

    fn supports(&self, from: &Language, to: &Language) -> bool {
        self.supported_pairs.contains(&(from.clone(), to.clone()))
    }

    async fn is_ready(&self) -> bool {
        // Without the onnx feature, local translation is never ready
        false
    }

    fn name(&self) -> &str {
        "NLLB-200"
    }
}

// ────────────────────────────────────────────────────────
// Stub translator for testing
// ────────────────────────────────────────────────────────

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
