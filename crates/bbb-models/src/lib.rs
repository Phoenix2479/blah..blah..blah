#![allow(clippy::items_after_test_module)]
//! Model management for downloading and caching AI models

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

pub mod download;
pub mod manager;

pub use download::ModelDownloader;
pub use manager::ModelManager;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Model not found: {0}")]
    NotFound(String),
    #[error("Download failed: {0}")]
    DownloadFailed(String),
    #[error("Checksum verification failed")]
    ChecksumFailed,
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub model_type: ModelType,
    pub url: String,
    pub checksum: String,
    pub size_bytes: u64,
    pub version: String,
    pub languages: Vec<String>,
    #[serde(default)]
    pub quantization: ModelQuantization,
    #[serde(skip)]
    pub local_path: Option<PathBuf>,
}

/// Quantization level for ONNX models
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ModelQuantization {
    #[default]
    FP32,
    FP16,
    INT8,
    INT4,
}

impl std::fmt::Display for ModelQuantization {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModelQuantization::FP32 => write!(f, "FP32"),
            ModelQuantization::FP16 => write!(f, "FP16"),
            ModelQuantization::INT8 => write!(f, "INT8"),
            ModelQuantization::INT4 => write!(f, "INT4"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelType {
    Whisper,
    Nllb,
    PiperVoice,
    Vad,
    Custom,
}

impl ModelInfo {
    /// Check if this model has a known checksum for verification
    pub fn has_checksum(&self) -> bool {
        !self.checksum.is_empty()
    }
}

pub struct ModelRegistry;

impl ModelRegistry {
    /// Whisper model definitions.
    /// TODO: Populate checksums after downloading and verifying each model:
    ///   sha256sum ggml-tiny.bin ggml-base.bin ggml-small.bin
    pub fn whisper_models() -> Vec<ModelInfo> {
        vec![
            ModelInfo {
                id: "whisper-tiny".to_string(),
                name: "Whisper Tiny".to_string(),
                description: "Fastest, lowest accuracy (75MB)".to_string(),
                model_type: ModelType::Whisper,
                url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin"
                    .to_string(),
                checksum: "".to_string(),
                size_bytes: 77_691_713,
                version: "1.0".to_string(),
                languages: vec!["multilingual".to_string()],
                quantization: ModelQuantization::FP32,
                local_path: None,
            },
            ModelInfo {
                id: "whisper-base".to_string(),
                name: "Whisper Base".to_string(),
                description: "Good balance of speed and accuracy (148MB)".to_string(),
                model_type: ModelType::Whisper,
                url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin"
                    .to_string(),
                checksum: "".to_string(),
                size_bytes: 147_951_465,
                version: "1.0".to_string(),
                languages: vec!["multilingual".to_string()],
                quantization: ModelQuantization::FP32,
                local_path: None,
            },
            ModelInfo {
                id: "whisper-small".to_string(),
                name: "Whisper Small".to_string(),
                description: "Higher accuracy, moderate speed (466MB)".to_string(),
                model_type: ModelType::Whisper,
                url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin"
                    .to_string(),
                checksum: "".to_string(),
                size_bytes: 487_601_967,
                version: "1.0".to_string(),
                languages: vec!["multilingual".to_string()],
                quantization: ModelQuantization::FP32,
                local_path: None,
            },
            // Quantized variants
            ModelInfo {
                id: "whisper-tiny-q8".to_string(),
                name: "Whisper Tiny INT8".to_string(),
                description: "Quantized tiny model, 2x smaller (42MB)".to_string(),
                model_type: ModelType::Whisper,
                url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny-q8_0.bin"
                    .to_string(),
                checksum: "".to_string(),
                size_bytes: 42_000_000,
                version: "1.0".to_string(),
                languages: vec!["multilingual".to_string()],
                quantization: ModelQuantization::INT8,
                local_path: None,
            },
            ModelInfo {
                id: "whisper-base-q8".to_string(),
                name: "Whisper Base INT8".to_string(),
                description: "Quantized base model, 2x smaller (80MB)".to_string(),
                model_type: ModelType::Whisper,
                url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base-q8_0.bin"
                    .to_string(),
                checksum: "".to_string(),
                size_bytes: 80_000_000,
                version: "1.0".to_string(),
                languages: vec!["multilingual".to_string()],
                quantization: ModelQuantization::INT8,
                local_path: None,
            },
            ModelInfo {
                id: "whisper-small-q8".to_string(),
                name: "Whisper Small INT8".to_string(),
                description: "Quantized small model, 2x smaller (252MB)".to_string(),
                model_type: ModelType::Whisper,
                url:
                    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q8_0.bin"
                        .to_string(),
                checksum: "".to_string(),
                size_bytes: 252_000_000,
                version: "1.0".to_string(),
                languages: vec!["multilingual".to_string()],
                quantization: ModelQuantization::INT8,
                local_path: None,
            },
        ]
    }

    pub fn nllb_models() -> Vec<ModelInfo> {
        vec![ModelInfo {
            id: "nllb-200-distilled-600m".to_string(),
            name: "NLLB-200 Distilled 600M".to_string(),
            description: "200-language translation model (600MB ONNX)".to_string(),
            model_type: ModelType::Nllb,
            url: "https://huggingface.co/facebook/nllb-200-distilled-600M/resolve/main/onnx/encoder_model.onnx"
                .to_string(),
            checksum: "".to_string(), // ONNX checksum TBD after first download verification
            size_bytes: 637_000_000,
            version: "1.0".to_string(),
            languages: vec![
                "eng_Latn".to_string(), "spa_Latn".to_string(), "fra_Latn".to_string(),
                "deu_Latn".to_string(), "ita_Latn".to_string(), "por_Latn".to_string(),
                "rus_Cyrl".to_string(), "zho_Hans".to_string(), "jpn_Jpan".to_string(),
                "kor_Hang".to_string(), "ara_Arab".to_string(), "hin_Deva".to_string(),
            ],
            quantization: ModelQuantization::FP32,
            local_path: None,
        },
        ModelInfo {
            id: "nllb-200-distilled-600m-int8".to_string(),
            name: "NLLB-200 Distilled 600M INT8".to_string(),
            description: "Quantized 200-language translation model (320MB ONNX)".to_string(),
            model_type: ModelType::Nllb,
            url: "https://huggingface.co/facebook/nllb-200-distilled-600M/resolve/main/onnx/encoder_model_quantized.onnx"
                .to_string(),
            checksum: "".to_string(),
            size_bytes: 320_000_000,
            version: "1.0".to_string(),
            languages: vec![
                "eng_Latn".to_string(), "spa_Latn".to_string(), "fra_Latn".to_string(),
                "deu_Latn".to_string(), "ita_Latn".to_string(), "por_Latn".to_string(),
                "rus_Cyrl".to_string(), "zho_Hans".to_string(), "jpn_Jpan".to_string(),
                "kor_Hang".to_string(), "ara_Arab".to_string(), "hin_Deva".to_string(),
            ],
            quantization: ModelQuantization::INT8,
            local_path: None,
        }]
    }

    pub fn piper_models() -> Vec<ModelInfo> {
        vec![ModelInfo {
            id: "piper-en-us-lessac-medium".to_string(),
            name: "Piper EN-US Lessac Medium".to_string(),
            description: "English (US) TTS voice, medium quality (75MB)".to_string(),
            model_type: ModelType::PiperVoice,
            url: "https://huggingface.co/rhasspy/piper-voices/resolve/main/en/en_US/lessac/medium/en_US-lessac-medium.onnx"
                .to_string(),
            checksum: "".to_string(),
            size_bytes: 75_000_000,
            version: "1.0".to_string(),
            languages: vec!["en".to_string()],
            quantization: ModelQuantization::FP32,
            local_path: None,
        }]
    }

    /// Silero VAD model for voice activity detection
    pub fn vad_models() -> Vec<ModelInfo> {
        vec![ModelInfo {
            id: "silero-vad".to_string(),
            name: "Silero VAD".to_string(),
            description: "Voice Activity Detection model (~2MB)".to_string(),
            model_type: ModelType::Vad,
            url: "https://github.com/snakers4/silero-vad/raw/master/files/silero_vad.onnx"
                .to_string(),
            checksum: "".to_string(),
            size_bytes: 2_000_000,
            version: "4.0".to_string(),
            languages: vec!["universal".to_string()],
            quantization: ModelQuantization::FP32,
            local_path: None,
        }]
    }

    pub fn all_models() -> Vec<ModelInfo> {
        let mut models = Self::whisper_models();
        models.extend(Self::nllb_models());
        models.extend(Self::piper_models());
        models.extend(Self::vad_models());
        models
    }

    pub fn get_model(id: &str) -> Option<ModelInfo> {
        Self::all_models().into_iter().find(|m| m.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_whisper_models_not_empty() {
        let models = ModelRegistry::whisper_models();
        assert!(models.len() >= 3);
    }

    #[test]
    fn test_nllb_models_exist() {
        let models = ModelRegistry::nllb_models();
        assert!(!models.is_empty());
        assert_eq!(models[0].model_type, ModelType::Nllb);
    }

    #[test]
    fn test_piper_models_exist() {
        let models = ModelRegistry::piper_models();
        assert!(!models.is_empty());
        assert_eq!(models[0].model_type, ModelType::PiperVoice);
    }

    #[test]
    fn test_all_models_includes_all_types() {
        let all = ModelRegistry::all_models();
        assert!(all.iter().any(|m| m.model_type == ModelType::Whisper));
        assert!(all.iter().any(|m| m.model_type == ModelType::Nllb));
        assert!(all.iter().any(|m| m.model_type == ModelType::PiperVoice));
        assert!(all.iter().any(|m| m.model_type == ModelType::Vad));
    }

    #[test]
    fn test_quantized_models_exist() {
        let all = ModelRegistry::all_models();
        let quantized: Vec<_> = all
            .iter()
            .filter(|m| m.quantization != ModelQuantization::FP32)
            .collect();
        assert!(
            !quantized.is_empty(),
            "Should have quantized model variants"
        );
        assert!(quantized
            .iter()
            .any(|m| m.quantization == ModelQuantization::INT8));
    }

    #[test]
    fn test_vad_model_found() {
        let model = ModelRegistry::get_model("silero-vad");
        assert!(model.is_some());
        assert_eq!(model.unwrap().model_type, ModelType::Vad);
    }

    #[test]
    fn test_no_duplicate_model_ids() {
        let all = ModelRegistry::all_models();
        let mut ids: Vec<&str> = all.iter().map(|m| m.id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all.len(), "Model IDs should be unique");
    }

    #[test]
    fn test_get_model_found() {
        let model = ModelRegistry::get_model("whisper-base");
        assert!(model.is_some());
        assert_eq!(model.unwrap().name, "Whisper Base");
    }

    #[test]
    fn test_get_model_not_found() {
        let model = ModelRegistry::get_model("nonexistent-model");
        assert!(model.is_none());
    }

    #[test]
    fn test_model_info_serialization() {
        let model = ModelRegistry::whisper_models().into_iter().next().unwrap();
        let json = serde_json::to_string(&model).unwrap();
        let deserialized: ModelInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.id, model.id);
        assert_eq!(deserialized.model_type, model.model_type);
    }

    #[test]
    fn test_default_models_dir() {
        let dir = default_models_dir();
        assert!(dir.to_string_lossy().contains("blah-blah-blah"));
    }

    #[test]
    fn test_model_urls_are_valid() {
        for model in ModelRegistry::all_models() {
            assert!(
                model.url.starts_with("https://"),
                "Model {} has invalid URL: {}",
                model.id,
                model.url
            );
        }
    }
}

pub fn default_models_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("blah-blah-blah/models")
}
