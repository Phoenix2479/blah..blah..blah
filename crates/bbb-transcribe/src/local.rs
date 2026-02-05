//! Local Whisper transcription using whisper.cpp

use crate::{Error, Result, Transcriber, Transcription};
use async_trait::async_trait;
use bbb_audio::AudioChunk;
use bbb_types::Language;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::process::Command;

/// Whisper model sizes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhisperModel {
    Tiny,
    Base,
    Small,
    Medium,
    LargeV2,
    LargeV3,
}

impl WhisperModel {
    /// Get the model filename
    pub fn filename(&self) -> &'static str {
        match self {
            WhisperModel::Tiny => "ggml-tiny.bin",
            WhisperModel::Base => "ggml-base.bin",
            WhisperModel::Small => "ggml-small.bin",
            WhisperModel::Medium => "ggml-medium.bin",
            WhisperModel::LargeV2 => "ggml-large-v2.bin",
            WhisperModel::LargeV3 => "ggml-large-v3.bin",
        }
    }

    /// Get approximate model size in MB
    pub fn size_mb(&self) -> usize {
        match self {
            WhisperModel::Tiny => 75,
            WhisperModel::Base => 142,
            WhisperModel::Small => 466,
            WhisperModel::Medium => 1500,
            WhisperModel::LargeV2 => 3000,
            WhisperModel::LargeV3 => 3100,
        }
    }

    /// Get download URL
    pub fn download_url(&self) -> String {
        format!(
            "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{}",
            self.filename()
        )
    }
}

/// Local Whisper transcriber
pub struct WhisperTranscriber {
    model_path: PathBuf,
    whisper_cli_path: PathBuf,
    language: Option<Language>,
}

impl WhisperTranscriber {
    /// Create a new Whisper transcriber
    pub fn new(model_path: PathBuf, whisper_cli_path: PathBuf) -> Self {
        Self {
            model_path,
            whisper_cli_path,
            language: None,
        }
    }

    /// Create with default paths
    pub fn with_defaults() -> Self {
        let models_dir = dirs::data_dir()
            .map(|d| d.join("blah-blah-blah/models"))
            .unwrap_or_else(|| PathBuf::from("./models"));

        Self {
            model_path: models_dir.join("ggml-base.bin"),
            whisper_cli_path: PathBuf::from("whisper-cli"),
            language: None,
        }
    }

    /// Set language hint
    pub fn with_language(mut self, language: Language) -> Self {
        self.language = Some(language);
        self
    }

    /// Check if model file exists
    pub fn model_exists(&self) -> bool {
        self.model_path.exists()
    }

    /// Download model if not present
    pub async fn download_model(&self, model: WhisperModel) -> Result<()> {
        if self.model_exists() {
            return Ok(());
        }

        // Ensure directory exists
        if let Some(parent) = self.model_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let url = model.download_url();
        let response = reqwest::get(&url).await?;

        if !response.status().is_success() {
            return Err(Error::ModelNotFound(format!(
                "Failed to download model: HTTP {}",
                response.status()
            )));
        }

        let bytes = response.bytes().await?;
        tokio::fs::write(&self.model_path, bytes).await?;

        Ok(())
    }
}

#[async_trait]
impl Transcriber for WhisperTranscriber {
    async fn transcribe(&self, audio: &AudioChunk) -> Result<Transcription> {
        if !self.model_exists() {
            return Err(Error::ModelNotFound(
                self.model_path.to_string_lossy().to_string(),
            ));
        }

        // Convert audio to WAV and save to temp file
        let temp_wav = tempfile::NamedTempFile::with_suffix(".wav")?;
        let wav_data = crate::audio_to_wav(audio)?;
        tokio::fs::write(temp_wav.path(), wav_data).await?;

        // Build command
        let mut cmd = Command::new(&self.whisper_cli_path);
        cmd.arg("-m")
            .arg(&self.model_path)
            .arg("-f")
            .arg(temp_wav.path())
            .arg("--output-json")
            .arg("--no-timestamps")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        // Add language hint if specified
        if let Some(lang) = &self.language {
            cmd.arg("-l").arg(lang.as_code());
        } else {
            cmd.arg("--detect-language");
        }

        // Run whisper-cli
        let output = cmd
            .output()
            .await
            .map_err(|e| Error::TranscriptionFailed(format!("Failed to run whisper-cli: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::TranscriptionFailed(format!(
                "whisper-cli failed: {}",
                stderr
            )));
        }

        // Parse output
        let stdout = String::from_utf8_lossy(&output.stdout);

        // Extract text from whisper output
        // This is a simplified parser - in production, use the JSON output
        let text = stdout
            .lines()
            .filter(|l| !l.starts_with('[') && !l.trim().is_empty())
            .collect::<Vec<_>>()
            .join(" ")
            .trim()
            .to_string();

        Ok(Transcription::new(
            text,
            self.language.clone().unwrap_or(Language::En),
        ))
    }

    async fn is_ready(&self) -> bool {
        self.model_exists()
    }

    fn language(&self) -> Option<Language> {
        self.language.clone()
    }
}

/// Stub transcriber for testing
pub struct StubTranscriber {
    text: String,
    language: Language,
}

impl StubTranscriber {
    /// Create a stub transcriber that returns fixed text
    pub fn new(text: String, language: Language) -> Self {
        Self { text, language }
    }
}

#[async_trait]
impl Transcriber for StubTranscriber {
    async fn transcribe(&self, _audio: &AudioChunk) -> Result<Transcription> {
        Ok(Transcription::new(self.text.clone(), self.language.clone()))
    }

    async fn is_ready(&self) -> bool {
        true
    }

    fn language(&self) -> Option<Language> {
        Some(self.language.clone())
    }
}
