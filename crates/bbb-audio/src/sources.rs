//! Audio source implementations

use crate::{AudioChunk, AudioDevice, AudioSource, Error, Result};
use async_trait::async_trait;
use cpal::traits::DeviceTrait;
use std::cell::RefCell;
use std::path::PathBuf;
use tokio::sync::mpsc;
use tokio::time::{interval, Duration};

/// System audio capture (loopback)
pub struct SystemAudioSource {
    device_id: RefCell<Option<String>>,
    capture: RefCell<super::capture::AudioCapture>,
    receiver: RefCell<Option<mpsc::Receiver<AudioChunk>>>,
}

impl SystemAudioSource {
    /// Create a new system audio source
    pub fn new() -> Self {
        use super::StreamConfig;
        Self {
            device_id: RefCell::new(None),
            capture: RefCell::new(super::capture::AudioCapture::new(StreamConfig::default())),
            receiver: RefCell::new(None),
        }
    }
}

impl Default for SystemAudioSource {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait(?Send)]
impl AudioSource for SystemAudioSource {
    async fn initialize(&self) -> Result<()> {
        // Try to find a loopback device for the current platform
        match super::platform::find_loopback_device() {
            Ok(Some(device)) => {
                if let Ok(name) = device.name() {
                    tracing::info!("System audio: using loopback device '{}'", name);
                    *self.device_id.borrow_mut() = Some(name);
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
        // Initialize receiver if needed (without holding borrow across await)
        {
            let mut receiver = self.receiver.borrow_mut();
            if receiver.is_none() {
                let device_id = self.device_id.borrow().clone();
                let mut capture = self.capture.borrow_mut();
                let rx = capture.start_input_capture(device_id.as_deref())?;
                *receiver = Some(rx);
            }
        }

        // Take the receiver temporarily to avoid holding RefCell across await
        let mut receiver = self.receiver.borrow_mut().take();
        let result = if let Some(ref mut rx) = receiver {
            rx.recv()
                .await
                .ok_or_else(|| Error::CaptureError("Channel closed".to_string()))
        } else {
            Err(Error::CaptureError("No receiver available".to_string()))
        };

        // Put it back
        *self.receiver.borrow_mut() = receiver;
        result
    }

    async fn stop(&self) -> Result<()> {
        self.capture.borrow_mut().stop()?;
        *self.receiver.borrow_mut() = None;
        Ok(())
    }

    async fn list_devices(&self) -> Result<Vec<AudioDevice>> {
        // Return platform-specific loopback devices + regular input devices
        let mut devices = super::platform::get_loopback_devices().unwrap_or_default();
        devices.extend(super::capture::AudioCapture::list_input_devices()?);
        Ok(devices)
    }

    async fn select_device(&self, device_id: &str) -> Result<()> {
        *self.device_id.borrow_mut() = Some(device_id.to_string());
        Ok(())
    }
}

/// Microphone audio source
pub struct MicrophoneSource {
    device_id: RefCell<Option<String>>,
    capture: RefCell<super::capture::AudioCapture>,
    receiver: RefCell<Option<mpsc::Receiver<AudioChunk>>>,
}

impl MicrophoneSource {
    /// Create a new microphone source
    pub fn new() -> Self {
        use super::StreamConfig;
        Self {
            device_id: RefCell::new(None),
            capture: RefCell::new(super::capture::AudioCapture::new(StreamConfig::default())),
            receiver: RefCell::new(None),
        }
    }
}

impl Default for MicrophoneSource {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait(?Send)]
impl AudioSource for MicrophoneSource {
    async fn initialize(&self) -> Result<()> {
        Ok(())
    }

    async fn capture(&self) -> Result<AudioChunk> {
        // Initialize receiver if needed (without holding borrow across await)
        {
            let mut receiver = self.receiver.borrow_mut();
            if receiver.is_none() {
                let device_id = self.device_id.borrow().clone();
                let mut capture = self.capture.borrow_mut();
                let rx = capture.start_input_capture(device_id.as_deref())?;
                *receiver = Some(rx);
            }
        }

        // Take the receiver temporarily to avoid holding RefCell across await
        let mut receiver = self.receiver.borrow_mut().take();
        let result = if let Some(ref mut rx) = receiver {
            rx.recv()
                .await
                .ok_or_else(|| Error::CaptureError("Channel closed".to_string()))
        } else {
            Err(Error::CaptureError("No receiver available".to_string()))
        };

        // Put it back
        *self.receiver.borrow_mut() = receiver;
        result
    }

    async fn stop(&self) -> Result<()> {
        self.capture.borrow_mut().stop()?;
        *self.receiver.borrow_mut() = None;
        Ok(())
    }

    async fn list_devices(&self) -> Result<Vec<AudioDevice>> {
        super::capture::AudioCapture::list_input_devices()
    }

    async fn select_device(&self, device_id: &str) -> Result<()> {
        *self.device_id.borrow_mut() = Some(device_id.to_string());
        Ok(())
    }
}

/// File-based audio source (for testing)
pub struct FileSource {
    path: PathBuf,
    chunks: RefCell<Vec<AudioChunk>>,
    position: RefCell<usize>,
}

impl FileSource {
    /// Create a new file source from a WAV file
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            chunks: RefCell::new(Vec::new()),
            position: RefCell::new(0),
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

        // Read samples based on format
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

        // Split into chunks of ~100ms
        let chunk_size = (sample_rate as usize * channels as usize) / 10;
        let mut chunks = Vec::new();

        for chunk_samples in samples.chunks(chunk_size) {
            chunks.push(AudioChunk::new(
                chunk_samples.to_vec(),
                sample_rate,
                channels,
            ));
        }

        *self.chunks.borrow_mut() = chunks;
        Ok(())
    }
}

#[async_trait(?Send)]
impl AudioSource for FileSource {
    async fn initialize(&self) -> Result<()> {
        self.load().await
    }

    async fn capture(&self) -> Result<AudioChunk> {
        // Get chunk without holding borrow across await
        let chunk = {
            let mut position = self.position.borrow_mut();
            let chunks = self.chunks.borrow();

            if *position >= chunks.len() {
                // Loop back to beginning
                *position = 0;
            }

            let chunk = chunks
                .get(*position)
                .cloned()
                .ok_or_else(|| Error::CaptureError("No audio chunks available".to_string()))?;

            *position += 1;
            chunk
        };

        // Simulate real-time capture delay
        tokio::time::sleep(Duration::from_millis(chunk.duration_ms)).await;

        Ok(chunk)
    }

    async fn stop(&self) -> Result<()> {
        *self.position.borrow_mut() = 0;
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
    tab_id: RefCell<Option<String>>,
    chunks: RefCell<Vec<AudioChunk>>,
}

impl BrowserTabSource {
    /// Create a new browser tab source
    pub fn new() -> Self {
        Self {
            tab_id: RefCell::new(None),
            chunks: RefCell::new(Vec::new()),
        }
    }

    /// Push audio chunk from browser extension
    pub fn push_chunk(&self, chunk: AudioChunk) {
        self.chunks.borrow_mut().push(chunk);
    }
}

impl Default for BrowserTabSource {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait(?Send)]
impl AudioSource for BrowserTabSource {
    async fn initialize(&self) -> Result<()> {
        // Browser tab audio is pushed from the extension
        Ok(())
    }

    async fn capture(&self) -> Result<AudioChunk> {
        // Wait for chunks to be pushed from browser extension
        let mut poll_interval = interval(Duration::from_millis(10));

        loop {
            poll_interval.tick().await;

            // Check and take chunk without holding borrow across await
            let chunk = {
                let mut chunks = self.chunks.borrow_mut();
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
        self.chunks.borrow_mut().clear();
        Ok(())
    }

    async fn list_devices(&self) -> Result<Vec<AudioDevice>> {
        // Browser tabs would be enumerated by the extension
        Ok(vec![])
    }

    async fn select_device(&self, device_id: &str) -> Result<()> {
        *self.tab_id.borrow_mut() = Some(device_id.to_string());
        Ok(())
    }
}
