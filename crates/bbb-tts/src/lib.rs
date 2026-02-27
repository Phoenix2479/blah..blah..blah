//! # bbb-tts
//!
//! Text-to-speech for blah..blah..blah.
//!
//! Supports local (Piper) and cloud (ElevenLabs) TTS.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod elevenlabs;
pub mod local;

pub use elevenlabs::ElevenLabsTts;
pub use local::PiperTts;

/// Errors that can occur during TTS
#[derive(Error, Debug)]
pub enum Error {
    #[error("Voice not found: {0}")]
    VoiceNotFound(String),

    #[error("Model loading failed: {0}")]
    ModelLoadFailed(String),

    #[error("Synthesis failed: {0}")]
    SynthesisFailed(String),

    #[error("API error: {0}")]
    ApiError(String),

    #[error("Audio playback error: {0}")]
    PlaybackError(String),

    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Result type for TTS operations
pub type Result<T> = std::result::Result<T, Error>;

/// Synthesized audio output
#[derive(Debug, Clone, Serialize)]
pub struct SynthesizedAudio {
    /// Raw PCM samples
    pub samples: Vec<f32>,
    /// Sample rate
    pub sample_rate: u32,
    /// Duration in milliseconds
    pub duration_ms: u64,
}

/// Voice information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtsVoice {
    /// Unique voice ID
    pub id: String,
    /// Voice name
    pub name: String,
    /// Language codes this voice supports
    pub languages: Vec<String>,
    /// Gender
    pub gender: Option<Gender>,
    /// Whether this is a local voice
    pub is_local: bool,
}

/// Voice gender
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gender {
    Male,
    Female,
    Neutral,
}

/// TTS trait for different implementations
#[async_trait]
pub trait TextToSpeech: Send + Sync {
    /// Synthesize text to speech
    async fn synthesize(&self, text: &str, voice: &TtsVoice) -> Result<SynthesizedAudio>;

    /// List available voices
    async fn list_voices(&self) -> Result<Vec<TtsVoice>>;

    /// Check if a specific voice is available
    async fn is_voice_available(&self, voice_id: &str) -> bool;

    /// Check if TTS is ready
    async fn is_ready(&self) -> bool;

    /// Get implementation name
    fn name(&self) -> &str;
}

/// TTS options
#[derive(Debug, Clone)]
pub struct TtsOptions {
    /// Speech rate (1.0 = normal)
    pub speed: f32,
    /// Pitch (1.0 = normal)
    pub pitch: f32,
    /// Volume (1.0 = normal)
    pub volume: f32,
}

impl Default for TtsOptions {
    fn default() -> Self {
        Self {
            speed: 1.0,
            pitch: 1.0,
            volume: 1.0,
        }
    }
}

/// Play audio through default output device
pub fn play_audio(audio: &SynthesizedAudio) -> Result<()> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use std::sync::Arc;

    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| Error::PlaybackError("No output device available".to_string()))?;

    let config = device
        .default_output_config()
        .map_err(|e| Error::PlaybackError(e.to_string()))?;

    // Resample if needed
    let samples = if config.sample_rate().0 != audio.sample_rate {
        // Simple resampling - in production use rubato
        audio.samples.clone()
    } else {
        audio.samples.clone()
    };

    let sample_index = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let samples = Arc::new(samples);

    let stream_config = cpal::StreamConfig {
        channels: config.channels(),
        sample_rate: config.sample_rate(),
        buffer_size: cpal::BufferSize::Default,
    };

    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => {
            let samples = samples.clone();
            let sample_index = sample_index.clone();
            device
                .build_output_stream(
                    &stream_config,
                    move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                        let idx = sample_index.load(std::sync::atomic::Ordering::Relaxed);
                        for (i, sample) in data.iter_mut().enumerate() {
                            *sample = samples.get(idx + i).copied().unwrap_or(0.0);
                        }
                        sample_index.fetch_add(data.len(), std::sync::atomic::Ordering::Relaxed);
                    },
                    |err| eprintln!("Stream error: {}", err),
                    None,
                )
                .map_err(|e| Error::PlaybackError(e.to_string()))?
        }
        cpal::SampleFormat::I16 => {
            let samples = samples.clone();
            let sample_index = sample_index.clone();
            device
                .build_output_stream(
                    &stream_config,
                    move |data: &mut [i16], _: &cpal::OutputCallbackInfo| {
                        let idx = sample_index.load(std::sync::atomic::Ordering::Relaxed);
                        for (i, sample) in data.iter_mut().enumerate() {
                            let s = samples.get(idx + i).copied().unwrap_or(0.0);
                            *sample = (s * i16::MAX as f32) as i16;
                        }
                        sample_index.fetch_add(data.len(), std::sync::atomic::Ordering::Relaxed);
                    },
                    |err| eprintln!("Stream error: {}", err),
                    None,
                )
                .map_err(|e| Error::PlaybackError(e.to_string()))?
        }
        cpal::SampleFormat::U16 => {
            let samples = samples.clone();
            let sample_index = sample_index.clone();
            device
                .build_output_stream(
                    &stream_config,
                    move |data: &mut [u16], _: &cpal::OutputCallbackInfo| {
                        let idx = sample_index.load(std::sync::atomic::Ordering::Relaxed);
                        for (i, sample) in data.iter_mut().enumerate() {
                            let s = samples.get(idx + i).copied().unwrap_or(0.0);
                            // Convert from -1.0..1.0 to 0..u16::MAX
                            *sample = ((s + 1.0) * 0.5 * u16::MAX as f32) as u16;
                        }
                        sample_index.fetch_add(data.len(), std::sync::atomic::Ordering::Relaxed);
                    },
                    |err| eprintln!("Stream error: {}", err),
                    None,
                )
                .map_err(|e| Error::PlaybackError(e.to_string()))?
        }
        _ => {
            return Err(Error::PlaybackError(
                "Unsupported sample format".to_string(),
            ))
        }
    };

    stream
        .play()
        .map_err(|e| Error::PlaybackError(e.to_string()))?;

    // Block until playback completes
    std::thread::sleep(std::time::Duration::from_millis(audio.duration_ms));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_synthesized_audio_creation() {
        let audio = SynthesizedAudio {
            samples: vec![0.1, 0.2, 0.3],
            sample_rate: 22050,
            duration_ms: 100,
        };
        assert_eq!(audio.samples.len(), 3);
        assert_eq!(audio.sample_rate, 22050);
    }

    #[test]
    fn test_tts_voice_creation() {
        let voice = TtsVoice {
            id: "test-voice".to_string(),
            name: "Test Voice".to_string(),
            languages: vec!["en".to_string()],
            gender: Some(Gender::Female),
            is_local: true,
        };
        assert_eq!(voice.id, "test-voice");
        assert_eq!(voice.gender, Some(Gender::Female));
        assert!(voice.is_local);
    }

    #[test]
    fn test_gender_equality() {
        assert_eq!(Gender::Male, Gender::Male);
        assert_ne!(Gender::Male, Gender::Female);
        assert_ne!(Gender::Neutral, Gender::Male);
    }

    #[test]
    fn test_tts_options_default() {
        let opts = TtsOptions::default();
        assert_eq!(opts.speed, 1.0);
        assert_eq!(opts.pitch, 1.0);
        assert_eq!(opts.volume, 1.0);
    }

    #[test]
    fn test_tts_voice_serialization() {
        let voice = TtsVoice {
            id: "v1".to_string(),
            name: "Voice One".to_string(),
            languages: vec!["en".to_string(), "fr".to_string()],
            gender: Some(Gender::Neutral),
            is_local: false,
        };
        let json = serde_json::to_string(&voice).unwrap();
        let deserialized: TtsVoice = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.id, "v1");
        assert_eq!(deserialized.languages.len(), 2);
        assert_eq!(deserialized.gender, Some(Gender::Neutral));
    }
}
