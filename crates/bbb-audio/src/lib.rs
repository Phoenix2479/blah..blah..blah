//! # bbb-audio
//!
//! Audio capture abstraction for blah..blah..blah.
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
pub mod sources;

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
#[async_trait(?Send)]
pub trait AudioSource {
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
