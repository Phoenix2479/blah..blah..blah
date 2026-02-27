//! # bbb-audio
//!
//! Audio capture abstraction for blah-blah-blah.
//!
//! Provides unified interface for capturing audio from different sources:
//! - System audio (loopback)
//! - Microphone
//! - Browser tab audio (via extension)
//! - File input

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

pub mod capture;
pub mod platform;
pub mod sources;
#[cfg(feature = "vad")]
pub mod vad;

pub use capture::AudioCapture;
pub use sources::{FileSource, MicrophoneSource, SystemAudioSource};

/// Errors that can occur in audio operations
#[derive(Error, Debug)]
pub enum Error {
    #[error("Audio device not found: {0}")]
    DeviceNotFound(String),

    #[error("Audio format not supported: {0}")]
    UnsupportedFormat(String),

    #[error("Failed to initialize audio: {0}")]
    InitializationFailed(String),

    #[error("Audio capture error: {0}")]
    CaptureError(String),

    #[error("Platform not supported: {0}")]
    PlatformNotSupported(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("VAD initialization error: {0}")]
    VadInit(String),

    #[error("VAD processing error: {0}")]
    VadProcess(String),
}

/// Result type for audio operations
pub type Result<T> = std::result::Result<T, Error>;

/// A chunk of audio data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioChunk {
    /// Raw PCM samples (f32, -1.0 to 1.0)
    pub samples: Vec<f32>,
    /// Sample rate in Hz
    pub sample_rate: u32,
    /// Number of channels
    pub channels: u16,
    /// Duration in milliseconds
    pub duration_ms: u64,
    /// Timestamp when captured
    pub timestamp: DateTime<Utc>,
}

impl AudioChunk {
    /// Create a new audio chunk
    pub fn new(samples: Vec<f32>, sample_rate: u32, channels: u16) -> Self {
        let duration_ms = (samples.len() as u64 * 1000) / (sample_rate as u64 * channels as u64);
        Self {
            samples,
            sample_rate,
            channels,
            duration_ms,
            timestamp: Utc::now(),
        }
    }

    /// Resample to a different sample rate
    pub fn resample(&self, target_rate: u32) -> Result<Self> {
        if self.sample_rate == target_rate {
            return Ok(self.clone());
        }

        use rubato::{Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType};

        let params = SincInterpolationParameters {
            sinc_len: 256,
            f_cutoff: 0.95,
            interpolation: SincInterpolationType::Linear,
            oversampling_factor: 128,
            window: rubato::WindowFunction::BlackmanHarris2,
        };

        let mut resampler = SincFixedIn::<f64>::new(
            target_rate as f64 / self.sample_rate as f64,
            2.0,
            params,
            self.samples.len(),
            1,
        )
        .map_err(|e| Error::CaptureError(format!("Resampler creation failed: {}", e)))?;

        let samples_f64: Vec<f64> = self.samples.iter().map(|&s| s as f64).collect();
        let resampled = resampler
            .process(&[samples_f64.as_slice()], None)
            .map_err(|e| Error::CaptureError(format!("Resampling failed: {}", e)))?;

        let samples_f32: Vec<f32> = resampled[0].iter().map(|&s| s as f32).collect();

        Ok(Self::new(samples_f32, target_rate, self.channels))
    }

    /// Convert to mono (average all channels)
    pub fn to_mono(&self) -> Self {
        if self.channels == 1 {
            return self.clone();
        }

        let samples_per_channel = self.samples.len() / self.channels as usize;
        let mut mono_samples = Vec::with_capacity(samples_per_channel);

        for i in 0..samples_per_channel {
            let sum: f32 = (0..self.channels as usize)
                .map(|ch| self.samples[i * self.channels as usize + ch])
                .sum();
            mono_samples.push(sum / self.channels as f32);
        }

        Self::new(mono_samples, self.sample_rate, 1)
    }

    /// Check if the chunk is silent (below threshold)
    pub fn is_silent(&self, threshold: f32) -> bool {
        self.samples.iter().all(|&s| s.abs() < threshold)
    }

    /// Get RMS (root mean square) amplitude
    pub fn rms(&self) -> f32 {
        if self.samples.is_empty() {
            return 0.0;
        }
        let sum_squares: f32 = self.samples.iter().map(|&s| s * s).sum();
        (sum_squares / self.samples.len() as f32).sqrt()
    }
}

/// Audio source trait for different capture methods
#[async_trait]
pub trait AudioSource: Send + Sync {
    /// Initialize the audio source
    async fn initialize(&self) -> Result<()>;

    /// Capture a chunk of audio
    async fn capture(&self) -> Result<AudioChunk>;

    /// Stop capturing
    async fn stop(&self) -> Result<()>;

    /// Get available devices (if applicable)
    async fn list_devices(&self) -> Result<Vec<AudioDevice>>;

    /// Select a specific device
    async fn select_device(&self, device_id: &str) -> Result<()>;
}

/// Information about an audio device
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDevice {
    /// Unique device identifier
    pub id: String,
    /// Human-readable name
    pub name: String,
    /// Device description
    pub description: Option<String>,
    /// Whether this is an input device (microphone)
    pub is_input: bool,
    /// Whether this is an output device (speaker/loopback)
    pub is_output: bool,
    /// Supported sample rates
    pub sample_rates: Vec<u32>,
    /// Default sample rate
    pub default_sample_rate: u32,
}

impl fmt::Display for AudioDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let device_type = if self.is_input {
            "Input"
        } else if self.is_output {
            "Output"
        } else {
            "Unknown"
        };
        write!(f, "{} [{}]", self.name, device_type)
    }
}

/// Audio format specification
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioFormat {
    F32,
    I16,
    I24,
    I32,
}

impl AudioFormat {
    /// Get size in bytes per sample
    pub fn size_bytes(&self) -> usize {
        match self {
            AudioFormat::F32 => 4,
            AudioFormat::I16 => 2,
            AudioFormat::I24 => 3,
            AudioFormat::I32 => 4,
        }
    }
}

/// Audio stream configuration
#[derive(Debug, Clone)]
pub struct StreamConfig {
    /// Sample rate in Hz
    pub sample_rate: u32,
    /// Number of channels
    pub channels: u16,
    /// Sample format
    pub format: AudioFormat,
    /// Buffer size (in samples)
    pub buffer_size: u32,
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self {
            sample_rate: 16000,
            channels: 1,
            format: AudioFormat::F32,
            buffer_size: 1024,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_chunk(samples: Vec<f32>, rate: u32, channels: u16) -> AudioChunk {
        AudioChunk::new(samples, rate, channels)
    }

    #[test]
    fn test_audio_chunk_new_duration() {
        let chunk = make_chunk(vec![0.0; 16000], 16000, 1);
        assert_eq!(chunk.duration_ms, 1000); // 1 second
    }

    #[test]
    fn test_audio_chunk_stereo_duration() {
        // 32000 samples at 16kHz stereo = 1 second
        let chunk = make_chunk(vec![0.0; 32000], 16000, 2);
        assert_eq!(chunk.duration_ms, 1000);
    }

    #[test]
    fn test_to_mono_passthrough() {
        let chunk = make_chunk(vec![0.5, -0.5, 0.3], 16000, 1);
        let mono = chunk.to_mono();
        assert_eq!(mono.channels, 1);
        assert_eq!(mono.samples.len(), 3);
    }

    #[test]
    fn test_to_mono_stereo() {
        // Stereo: [L0, R0, L1, R1] -> mono: [(L0+R0)/2, (L1+R1)/2]
        let chunk = make_chunk(vec![1.0, 0.0, 0.0, 1.0], 16000, 2);
        let mono = chunk.to_mono();
        assert_eq!(mono.channels, 1);
        assert_eq!(mono.samples.len(), 2);
        assert!((mono.samples[0] - 0.5).abs() < 1e-6);
        assert!((mono.samples[1] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_is_silent_true() {
        let chunk = make_chunk(vec![0.001, -0.001, 0.0005], 16000, 1);
        assert!(chunk.is_silent(0.01));
    }

    #[test]
    fn test_is_silent_false() {
        let chunk = make_chunk(vec![0.5, -0.3, 0.1], 16000, 1);
        assert!(!chunk.is_silent(0.01));
    }

    #[test]
    fn test_rms_silence() {
        let chunk = make_chunk(vec![0.0; 100], 16000, 1);
        assert_eq!(chunk.rms(), 0.0);
    }

    #[test]
    fn test_rms_constant() {
        let chunk = make_chunk(vec![0.5; 100], 16000, 1);
        assert!((chunk.rms() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_rms_empty() {
        let chunk = make_chunk(vec![], 16000, 1);
        assert_eq!(chunk.rms(), 0.0);
    }

    #[test]
    fn test_resample_same_rate() {
        let chunk = make_chunk(vec![0.1, 0.2, 0.3], 16000, 1);
        let resampled = chunk.resample(16000).unwrap();
        assert_eq!(resampled.sample_rate, 16000);
        assert_eq!(resampled.samples.len(), 3);
    }

    #[test]
    fn test_resample_sine_wave() {
        // Generate a 440Hz sine wave at 44100Hz, resample to 16000Hz
        let sample_rate = 44100;
        let freq = 440.0;
        let duration_samples = sample_rate; // 1 second
        let samples: Vec<f32> = (0..duration_samples)
            .map(|i| (2.0 * std::f32::consts::PI * freq * i as f32 / sample_rate as f32).sin())
            .collect();

        let chunk = make_chunk(samples, sample_rate, 1);
        let resampled = chunk.resample(16000).unwrap();
        assert_eq!(resampled.sample_rate, 16000);
        // Resampled should have roughly 16000/44100 * original_len samples
        let expected_len = (16000.0 / 44100.0 * duration_samples as f64) as usize;
        let diff = (resampled.samples.len() as i64 - expected_len as i64).unsigned_abs();
        assert!(
            diff < 100,
            "Expected ~{} samples, got {}",
            expected_len,
            resampled.samples.len()
        );
    }

    #[test]
    fn test_audio_format_size() {
        assert_eq!(AudioFormat::F32.size_bytes(), 4);
        assert_eq!(AudioFormat::I16.size_bytes(), 2);
        assert_eq!(AudioFormat::I24.size_bytes(), 3);
        assert_eq!(AudioFormat::I32.size_bytes(), 4);
    }

    #[test]
    fn test_stream_config_default() {
        let config = StreamConfig::default();
        assert_eq!(config.sample_rate, 16000);
        assert_eq!(config.channels, 1);
        assert_eq!(config.format, AudioFormat::F32);
    }

    #[test]
    fn test_audio_device_display() {
        let dev = AudioDevice {
            id: "test".to_string(),
            name: "My Mic".to_string(),
            description: None,
            is_input: true,
            is_output: false,
            sample_rates: vec![44100],
            default_sample_rate: 44100,
        };
        assert_eq!(format!("{}", dev), "My Mic [Input]");
    }
}
