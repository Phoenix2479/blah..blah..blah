//! Audio source implementations

use crate::{AudioChunk, AudioDevice, AudioSource, Error, Result};
use async_trait::async_trait;
use cpal::traits::DeviceTrait;
use std::path::PathBuf;
use tokio::sync::Mutex;
use tokio::time::{interval, Duration};

/// System audio capture (loopback)
pub struct SystemAudioSource {
    device_id: Mutex<Option<String>>,
    capture: Mutex<super::capture::AudioCapture>,
    receiver: Mutex<Option<tokio::sync::mpsc::Receiver<AudioChunk>>>,
}

impl SystemAudioSource {
    /// Create a new system audio source
    pub fn new() -> Self {
        use super::StreamConfig;
        Self {
            device_id: Mutex::new(None),
            capture: Mutex::new(super::capture::AudioCapture::new(StreamConfig::default())),
            receiver: Mutex::new(None),
        }
    }

    /// List loopback devices (standalone, no trait needed)
    pub fn list_loopback_devices() -> Result<Vec<AudioDevice>> {
        let mut devices = super::platform::get_loopback_devices().unwrap_or_default();
        devices.extend(super::capture::AudioCapture::list_input_devices()?);
        Ok(devices)
    }
}

impl Default for SystemAudioSource {
    fn default() -> Self {
        Self::new()
    }
}

// SAFETY: All fields are behind tokio::sync::Mutex, ensuring exclusive access.
// cpal::Stream contains raw pointers but is only accessed through the Mutex.
unsafe impl Send for SystemAudioSource {}
unsafe impl Sync for SystemAudioSource {}

#[async_trait]
impl AudioSource for SystemAudioSource {
    async fn initialize(&self) -> Result<()> {
        match super::platform::find_loopback_device() {
            Ok(Some(device)) => {
                if let Ok(name) = device.name() {
                    tracing::info!("System audio: using loopback device '{}'", name);
                    *self.device_id.lock().await = Some(name);
                }
            }
            Ok(None) => {
                tracing::warn!(
                    "No loopback device found. {}",
                    super::platform::get_setup_instructions()
                );
            }
            Err(e) => {
                tracing::warn!("Failed to detect loopback device: {}", e);
            }
        }
        Ok(())
    }

    async fn capture(&self) -> Result<AudioChunk> {
        {
            let mut receiver = self.receiver.lock().await;
            if receiver.is_none() {
                let device_id = self.device_id.lock().await.clone();
                let mut capture = self.capture.lock().await;
                let rx = capture.start_input_capture(device_id.as_deref())?;
                *receiver = Some(rx);
            }
        }

        let mut receiver = self.receiver.lock().await;
        if let Some(ref mut rx) = *receiver {
            rx.recv()
                .await
                .ok_or_else(|| Error::CaptureError("Channel closed".to_string()))
        } else {
            Err(Error::CaptureError("No receiver available".to_string()))
        }
    }

    async fn stop(&self) -> Result<()> {
        self.capture.lock().await.stop()?;
        *self.receiver.lock().await = None;
        Ok(())
    }

    async fn list_devices(&self) -> Result<Vec<AudioDevice>> {
        let mut devices = super::platform::get_loopback_devices().unwrap_or_default();
        devices.extend(super::capture::AudioCapture::list_input_devices()?);
        Ok(devices)
    }

    async fn select_device(&self, device_id: &str) -> Result<()> {
        *self.device_id.lock().await = Some(device_id.to_string());
        Ok(())
    }
}

/// Microphone audio source
pub struct MicrophoneSource {
    device_id: Mutex<Option<String>>,
    capture: Mutex<super::capture::AudioCapture>,
    receiver: Mutex<Option<tokio::sync::mpsc::Receiver<AudioChunk>>>,
}

impl MicrophoneSource {
    /// Create a new microphone source
    pub fn new() -> Self {
        use super::StreamConfig;
        Self {
            device_id: Mutex::new(None),
            capture: Mutex::new(super::capture::AudioCapture::new(StreamConfig::default())),
            receiver: Mutex::new(None),
        }
    }

    /// List microphone devices (standalone, no trait needed)
    pub fn list_mic_devices() -> Result<Vec<AudioDevice>> {
        super::capture::AudioCapture::list_input_devices()
    }
}

impl Default for MicrophoneSource {
    fn default() -> Self {
        Self::new()
    }
}

// SAFETY: All fields are behind tokio::sync::Mutex, ensuring exclusive access.
unsafe impl Send for MicrophoneSource {}
unsafe impl Sync for MicrophoneSource {}

#[async_trait]
impl AudioSource for MicrophoneSource {
    async fn initialize(&self) -> Result<()> {
        Ok(())
    }

    async fn capture(&self) -> Result<AudioChunk> {
        {
            let mut receiver = self.receiver.lock().await;
            if receiver.is_none() {
                let device_id = self.device_id.lock().await.clone();
                let mut capture = self.capture.lock().await;
                let rx = capture.start_input_capture(device_id.as_deref())?;
                *receiver = Some(rx);
            }
        }

        let mut receiver = self.receiver.lock().await;
        if let Some(ref mut rx) = *receiver {
            rx.recv()
                .await
                .ok_or_else(|| Error::CaptureError("Channel closed".to_string()))
        } else {
            Err(Error::CaptureError("No receiver available".to_string()))
        }
    }

    async fn stop(&self) -> Result<()> {
        self.capture.lock().await.stop()?;
        *self.receiver.lock().await = None;
        Ok(())
    }

    async fn list_devices(&self) -> Result<Vec<AudioDevice>> {
        super::capture::AudioCapture::list_input_devices()
    }

    async fn select_device(&self, device_id: &str) -> Result<()> {
        *self.device_id.lock().await = Some(device_id.to_string());
        Ok(())
    }
}

/// File-based audio source (for testing)
pub struct FileSource {
    path: PathBuf,
    chunks: Mutex<Vec<AudioChunk>>,
    position: Mutex<usize>,
}

impl FileSource {
    /// Create a new file source from a WAV file
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            chunks: Mutex::new(Vec::new()),
            position: Mutex::new(0),
        }
    }

    /// Load audio from WAV file
    async fn load(&self) -> Result<()> {
        use hound::WavReader;
        use std::fs::File;
        use std::io::BufReader;

        let file = File::open(&self.path)?;
        let reader = BufReader::new(file);
        let mut wav_reader =
            WavReader::new(reader).map_err(|e| Error::CaptureError(e.to_string()))?;

        let spec = wav_reader.spec();
        let sample_rate = spec.sample_rate;
        let channels = spec.channels;

        let samples: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Float => {
                wav_reader.samples::<f32>().filter_map(|s| s.ok()).collect()
            }
            hound::SampleFormat::Int => wav_reader
                .samples::<i16>()
                .filter_map(|s| s.ok())
                .map(|s| s as f32 / i16::MAX as f32)
                .collect(),
        };

        let chunk_size = (sample_rate as usize * channels as usize) / 10;
        let mut chunks = Vec::new();

        for chunk_samples in samples.chunks(chunk_size) {
            chunks.push(AudioChunk::new(
                chunk_samples.to_vec(),
                sample_rate,
                channels,
            ));
        }

        *self.chunks.lock().await = chunks;
        Ok(())
    }
}

#[async_trait]
impl AudioSource for FileSource {
    async fn initialize(&self) -> Result<()> {
        self.load().await
    }

    async fn capture(&self) -> Result<AudioChunk> {
        let chunk = {
            let mut position = self.position.lock().await;
            let chunks = self.chunks.lock().await;

            if *position >= chunks.len() {
                *position = 0;
            }

            let chunk = chunks
                .get(*position)
                .cloned()
                .ok_or_else(|| Error::CaptureError("No audio chunks available".to_string()))?;

            *position += 1;
            chunk
        };

        tokio::time::sleep(Duration::from_millis(chunk.duration_ms)).await;

        Ok(chunk)
    }

    async fn stop(&self) -> Result<()> {
        *self.position.lock().await = 0;
        Ok(())
    }

    async fn list_devices(&self) -> Result<Vec<AudioDevice>> {
        Ok(vec![AudioDevice {
            id: self.path.to_string_lossy().to_string(),
            name: self
                .path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
            description: Some(format!("File: {}", self.path.display())),
            is_input: true,
            is_output: false,
            sample_rates: vec![16000, 44100, 48000],
            default_sample_rate: 44100,
        }])
    }

    async fn select_device(&self, _device_id: &str) -> Result<()> {
        Ok(())
    }
}

/// Browser tab audio source (for extension)
pub struct BrowserTabSource {
    tab_id: Mutex<Option<String>>,
    chunks: Mutex<Vec<AudioChunk>>,
}

impl BrowserTabSource {
    /// Create a new browser tab source
    pub fn new() -> Self {
        Self {
            tab_id: Mutex::new(None),
            chunks: Mutex::new(Vec::new()),
        }
    }

    /// Push audio chunk from browser extension
    pub async fn push_chunk(&self, chunk: AudioChunk) {
        self.chunks.lock().await.push(chunk);
    }
}

impl Default for BrowserTabSource {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AudioSource for BrowserTabSource {
    async fn initialize(&self) -> Result<()> {
        Ok(())
    }

    async fn capture(&self) -> Result<AudioChunk> {
        let mut poll_interval = interval(Duration::from_millis(10));

        loop {
            poll_interval.tick().await;

            let chunk = {
                let mut chunks = self.chunks.lock().await;
                if !chunks.is_empty() {
                    Some(chunks.remove(0))
                } else {
                    None
                }
            };

            if let Some(c) = chunk {
                return Ok(c);
            }
        }
    }

    async fn stop(&self) -> Result<()> {
        self.chunks.lock().await.clear();
        Ok(())
    }

    async fn list_devices(&self) -> Result<Vec<AudioDevice>> {
        Ok(vec![])
    }

    async fn select_device(&self, device_id: &str) -> Result<()> {
        *self.tab_id.lock().await = Some(device_id.to_string());
        Ok(())
    }
}
