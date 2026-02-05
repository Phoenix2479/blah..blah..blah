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
    #[serde(skip)]
    pub local_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelType {
    Whisper,
    Nllb,
    PiperVoice,
    Custom,
}

pub struct ModelRegistry;

impl ModelRegistry {
    pub fn whisper_models() -> Vec<ModelInfo> {
        vec![
            ModelInfo {
                id: "whisper-tiny".to_string(),
                name: "Whisper Tiny".to_string(),
                description: "Fastest, lowest accuracy (75MB)".to_string(),
                model_type: ModelType::Whisper,
                url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin"
                    .to_string(),
                checksum: "abc123".to_string(),
                size_bytes: 77_000_000,
                version: "1.0".to_string(),
                languages: vec!["multilingual".to_string()],
                local_path: None,
            },
            ModelInfo {
                id: "whisper-base".to_string(),
                name: "Whisper Base".to_string(),
                description: "Good balance of speed and accuracy (148MB)".to_string(),
                model_type: ModelType::Whisper,
                url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin"
                    .to_string(),
                checksum: "def456".to_string(),
                size_bytes: 148_000_000,
                version: "1.0".to_string(),
                languages: vec!["multilingual".to_string()],
                local_path: None,
            },
        ]
    }

    pub fn get_model(id: &str) -> Option<ModelInfo> {
        Self::whisper_models().into_iter().find(|m| m.id == id)
    }
}

pub fn default_models_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("blah-blah-blah/models")
}
