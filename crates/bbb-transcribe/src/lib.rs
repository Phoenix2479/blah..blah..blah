#![allow(clippy::items_after_test_module)]
//! # bbb-transcribe
//!
//! Speech-to-text transcription for blah..blah..blah.
//!
//! Supports both local (Whisper) and cloud (OpenAI) transcription.

use async_trait::async_trait;
use bbb_audio::AudioChunk;
use bbb_types::Language;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod local;
#[cfg(feature = "onnx-whisper")]
pub mod onnx;
pub mod openai;

pub use local::{StubTranscriber, WhisperTranscriber};
#[cfg(feature = "onnx-whisper")]
pub use onnx::OnnxWhisperTranscriber;
pub use openai::OpenAiTranscriber;

/// Errors that can occur during transcription
#[derive(Error, Debug)]
pub enum Error {
    #[error("Model not found: {0}")]
    ModelNotFound(String),

    #[error("Model loading failed: {0}")]
    ModelLoadFailed(String),

    #[error("Transcription failed: {0}")]
    TranscriptionFailed(String),

    #[error("API error: {0}")]
    ApiError(String),

    #[error("Invalid audio format: {0}")]
    InvalidAudio(String),

    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Result type for transcription operations
pub type Result<T> = std::result::Result<T, Error>;

/// A transcription result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transcription {
    /// The transcribed text
    pub text: String,
    /// Detected or specified language
    pub language: Language,
    /// Confidence score (0.0 - 1.0)
    pub confidence: f32,
    /// Start time in milliseconds from audio start
    pub start_ms: u64,
    /// End time in milliseconds from audio start
    pub end_ms: u64,
    /// Word-level timestamps (if available)
    pub words: Vec<WordTimestamp>,
}

impl Transcription {
    /// Create a simple transcription result
    pub fn new(text: String, language: Language) -> Self {
        Self {
            text,
            language,
            confidence: 1.0,
            start_ms: 0,
            end_ms: 0,
            words: Vec::new(),
        }
    }

    /// Check if the transcription is empty or silence
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }
}

/// Word-level timestamp
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordTimestamp {
    /// The word
    pub word: String,
    /// Start time in milliseconds
    pub start_ms: u64,
    /// End time in milliseconds
    pub end_ms: u64,
    /// Confidence for this word
    pub confidence: f32,
}

/// Transcriber trait for different implementations
#[async_trait]
pub trait Transcriber: Send + Sync {
    /// Transcribe audio to text
    async fn transcribe(&self, audio: &AudioChunk) -> Result<Transcription>;

    /// Check if the transcriber is ready
    async fn is_ready(&self) -> bool;

    /// Get the language if known
    fn language(&self) -> Option<Language>;
}

/// Transcription options
#[derive(Debug, Clone)]
pub struct TranscriptionOptions {
    /// Language hint (None for auto-detect)
    pub language: Option<Language>,
    /// Whether to return word-level timestamps
    pub word_timestamps: bool,
    /// Initial prompt/context to guide transcription
    pub initial_prompt: Option<String>,
    /// Temperature for sampling (0.0 = deterministic)
    pub temperature: f32,
}

impl Default for TranscriptionOptions {
    fn default() -> Self {
        Self {
            language: None,
            word_timestamps: false,
            initial_prompt: None,
            temperature: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bbb_audio::AudioChunk;

    #[test]
    fn test_transcription_new() {
        let t = Transcription::new("hello".to_string(), Language::En);
        assert_eq!(t.text, "hello");
        assert_eq!(t.language, Language::En);
        assert_eq!(t.confidence, 1.0);
        assert!(t.words.is_empty());
    }

    #[test]
    fn test_transcription_is_empty() {
        let t = Transcription::new("".to_string(), Language::En);
        assert!(t.is_empty());

        let t2 = Transcription::new("  ".to_string(), Language::En);
        assert!(t2.is_empty());

        let t3 = Transcription::new("hello".to_string(), Language::En);
        assert!(!t3.is_empty());
    }

    #[test]
    fn test_audio_to_wav_roundtrip() {
        let samples = vec![0.0f32, 0.5, -0.5, 0.25, -0.25];
        let chunk = AudioChunk::new(samples.clone(), 16000, 1);
        let wav_bytes = audio_to_wav(&chunk).unwrap();

        // WAV header is 44 bytes, then 2 bytes per sample (16-bit)
        assert!(wav_bytes.len() >= 44 + samples.len() * 2);

        // Verify it starts with RIFF header
        assert_eq!(&wav_bytes[0..4], b"RIFF");
        assert_eq!(&wav_bytes[8..12], b"WAVE");
    }

    #[test]
    fn test_audio_to_wav_empty() {
        let chunk = AudioChunk::new(vec![], 16000, 1);
        let wav_bytes = audio_to_wav(&chunk).unwrap();
        // Should still produce a valid WAV header
        assert!(wav_bytes.len() >= 44);
    }

    #[tokio::test]
    async fn test_stub_transcriber() {
        let stub = StubTranscriber::new("test output".to_string(), Language::Es);
        assert!(stub.is_ready().await);
        assert_eq!(stub.language(), Some(Language::Es));

        let chunk = AudioChunk::new(vec![0.0; 1600], 16000, 1);
        let result = stub.transcribe(&chunk).await.unwrap();
        assert_eq!(result.text, "test output");
        assert_eq!(result.language, Language::Es);
    }

    #[test]
    fn test_transcription_options_default() {
        let opts = TranscriptionOptions::default();
        assert_eq!(opts.language, None);
        assert!(!opts.word_timestamps);
        assert_eq!(opts.temperature, 0.0);
    }
}

/// Convert audio chunk to WAV bytes for API transmission
pub fn audio_to_wav(audio: &AudioChunk) -> Result<Vec<u8>> {
    use std::io::Cursor;

    let spec = hound::WavSpec {
        channels: audio.channels,
        sample_rate: audio.sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec)
            .map_err(|e| Error::InvalidAudio(e.to_string()))?;

        for &sample in &audio.samples {
            let sample_i16 =
                (sample * i16::MAX as f32).clamp(i16::MIN as f32, i16::MAX as f32) as i16;
            writer
                .write_sample(sample_i16)
                .map_err(|e| Error::InvalidAudio(e.to_string()))?;
        }

        writer
            .finalize()
            .map_err(|e| Error::InvalidAudio(e.to_string()))?;
    }

    Ok(cursor.into_inner())
}
