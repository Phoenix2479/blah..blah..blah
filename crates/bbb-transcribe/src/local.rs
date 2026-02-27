//! Local Whisper transcription using whisper.cpp

use crate::{Error, Result, Transcriber, Transcription, WordTimestamp};
use async_trait::async_trait;
use bbb_audio::AudioChunk;
use bbb_types::Language;
use serde::Deserialize;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::process::Command;

/// JSON output from whisper.cpp `--output-json`
#[derive(Debug, Deserialize)]
struct WhisperJsonOutput {
    #[serde(default)]
    result: WhisperResult,
    #[serde(default)]
    transcription: Vec<WhisperSegment>,
}

/// Result metadata from whisper.cpp JSON
#[derive(Debug, Default, Deserialize)]
struct WhisperResult {
    #[serde(default)]
    language: String,
}

/// A transcription segment from whisper.cpp JSON
#[derive(Debug, Deserialize)]
struct WhisperSegment {
    #[serde(default)]
    offsets: WhisperOffsets,
    #[serde(default)]
    text: String,
    #[serde(default)]
    tokens: Vec<WhisperToken>,
}

/// Timestamp offsets in milliseconds
#[derive(Debug, Default, Deserialize)]
struct WhisperOffsets {
    #[serde(default)]
    from: u64,
    #[serde(default)]
    to: u64,
}

/// A token with timing info from whisper.cpp JSON
#[derive(Debug, Deserialize)]
struct WhisperToken {
    #[serde(default)]
    text: String,
    #[serde(default)]
    offsets: WhisperOffsets,
    /// Probability/confidence for this token
    #[serde(default)]
    p: f32,
}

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

        // Try to parse the JSON file whisper.cpp creates alongside the wav
        let json_path = temp_wav.path().with_extension("json");
        if let Ok(json_content) = tokio::fs::read_to_string(&json_path).await {
            if let Ok(parsed) = serde_json::from_str::<WhisperJsonOutput>(&json_content) {
                // Clean up the JSON file
                let _ = tokio::fs::remove_file(&json_path).await;

                // Detect language from JSON result
                let detected_lang = parse_whisper_language(&parsed.result.language)
                    .or_else(|| self.language.clone())
                    .unwrap_or(Language::En);

                // Combine all segment texts
                let text = parsed
                    .transcription
                    .iter()
                    .map(|s| s.text.as_str())
                    .collect::<Vec<_>>()
                    .join("")
                    .trim()
                    .to_string();

                // Extract word timestamps from tokens
                let words: Vec<WordTimestamp> = parsed
                    .transcription
                    .iter()
                    .flat_map(|seg| {
                        seg.tokens
                            .iter()
                            .filter(|t| !t.text.trim().is_empty())
                            .map(|t| WordTimestamp {
                                word: t.text.trim().to_string(),
                                start_ms: t.offsets.from,
                                end_ms: t.offsets.to,
                                confidence: t.p,
                            })
                    })
                    .collect();

                // Compute segment-level timing
                let start_ms = parsed
                    .transcription
                    .first()
                    .map(|s| s.offsets.from)
                    .unwrap_or(0);
                let end_ms = parsed
                    .transcription
                    .last()
                    .map(|s| s.offsets.to)
                    .unwrap_or(0);

                // Compute average confidence from tokens
                let (conf_sum, conf_count) = parsed
                    .transcription
                    .iter()
                    .flat_map(|s| s.tokens.iter())
                    .fold((0.0f32, 0u32), |(sum, count), t| (sum + t.p, count + 1));
                let confidence = if conf_count > 0 {
                    conf_sum / conf_count as f32
                } else {
                    1.0
                };

                return Ok(Transcription {
                    text,
                    language: detected_lang,
                    confidence,
                    start_ms,
                    end_ms,
                    words,
                });
            }
        }

        // Fallback: parse stdout with the line filter
        let stdout = String::from_utf8_lossy(&output.stdout);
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

/// Parse a whisper language code string into our Language enum
fn parse_whisper_language(code: &str) -> Option<Language> {
    match code.trim().to_lowercase().as_str() {
        "en" | "english" => Some(Language::En),
        "es" | "spanish" => Some(Language::Es),
        "fr" | "french" => Some(Language::Fr),
        "de" | "german" => Some(Language::De),
        "it" | "italian" => Some(Language::It),
        "pt" | "portuguese" => Some(Language::Pt),
        "ru" | "russian" => Some(Language::Ru),
        "zh" | "chinese" => Some(Language::Zh),
        "ja" | "japanese" => Some(Language::Ja),
        "ko" | "korean" => Some(Language::Ko),
        "ar" | "arabic" => Some(Language::Ar),
        "hi" | "hindi" => Some(Language::Hi),
        "nl" | "dutch" => Some(Language::Nl),
        "pl" | "polish" => Some(Language::Pl),
        "tr" | "turkish" => Some(Language::Tr),
        "vi" | "vietnamese" => Some(Language::Vi),
        "th" | "thai" => Some(Language::Th),
        "id" | "indonesian" => Some(Language::Id),
        "" => None,
        other => Some(Language::Other(other.to_string())),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_whisper_language() {
        assert_eq!(parse_whisper_language("en"), Some(Language::En));
        assert_eq!(parse_whisper_language("english"), Some(Language::En));
        assert_eq!(parse_whisper_language("ES"), Some(Language::Es));
        assert_eq!(parse_whisper_language(""), None);
        assert_eq!(
            parse_whisper_language("unknown_lang"),
            Some(Language::Other("unknown_lang".to_string()))
        );
    }

    #[test]
    fn test_whisper_json_parse_full() {
        let json = r#"{
            "result": { "language": "en" },
            "transcription": [
                {
                    "offsets": { "from": 0, "to": 3000 },
                    "text": " Hello world",
                    "tokens": [
                        { "text": " Hello", "offsets": { "from": 0, "to": 1500 }, "p": 0.95 },
                        { "text": " world", "offsets": { "from": 1500, "to": 3000 }, "p": 0.88 }
                    ]
                }
            ]
        }"#;

        let parsed: WhisperJsonOutput = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.result.language, "en");
        assert_eq!(parsed.transcription.len(), 1);
        assert_eq!(parsed.transcription[0].text, " Hello world");
        assert_eq!(parsed.transcription[0].tokens.len(), 2);
        assert!((parsed.transcription[0].tokens[0].p - 0.95).abs() < 1e-6);
    }

    #[test]
    fn test_whisper_json_parse_empty() {
        let json = r#"{ "transcription": [] }"#;
        let parsed: WhisperJsonOutput = serde_json::from_str(json).unwrap();
        assert!(parsed.transcription.is_empty());
        assert!(parsed.result.language.is_empty());
    }

    #[test]
    fn test_whisper_json_parse_missing_fields() {
        // Gracefully handle missing optional fields
        let json = r#"{ "transcription": [{ "text": "test" }] }"#;
        let parsed: WhisperJsonOutput = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.transcription[0].text, "test");
        assert_eq!(parsed.transcription[0].offsets.from, 0);
        assert!(parsed.transcription[0].tokens.is_empty());
    }

    #[test]
    fn test_whisper_model_filenames() {
        assert_eq!(WhisperModel::Tiny.filename(), "ggml-tiny.bin");
        assert_eq!(WhisperModel::Base.filename(), "ggml-base.bin");
        assert_eq!(WhisperModel::LargeV3.filename(), "ggml-large-v3.bin");
    }

    #[test]
    fn test_whisper_model_sizes() {
        assert!(WhisperModel::Tiny.size_mb() < WhisperModel::Base.size_mb());
        assert!(WhisperModel::Base.size_mb() < WhisperModel::Small.size_mb());
    }
}
