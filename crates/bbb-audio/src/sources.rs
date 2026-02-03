//! Audio source implementations

use crate::{AudioChunk, AudioDevice, AudioSource, Error, Result};
use async_trait::async_trait;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use tokio::time::{interval, Duration};

/// System audio capture (loopback)
pub struct SystemAudioSource {
    device_id: Arc<Mutex<Option<String>>>,
    capture: Arc<Mutex<super::capture::AudioCapture>>,
    receiver: Arc<Mutex<Option<mpsc::Receiver<AudioChunk>>>>,
}

impl SystemAudioSource {
    /// Create a new system audio source
    pub fn new() -> Self {
        use super::StreamConfig;
        Self {
            device_id: Arc::new(Mutex::new(None)),
            capture: Arc::new(Mutex::new(super::capture::AudioCapture::new(
                StreamConfig::default(),
            ))),
            receiver: Arc::new(Mutex::new(None)),
        }
    }
}

impl Default for SystemAudioSource {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AudioSource for SystemAudioSource {
    async fn initialize(&self) -> Result<()> {
        // Platform-specific initialization would go here
        // For now, we'll use the default input device as a placeholder
        Ok(())
    }

    async fn capture(&self) -> Result<AudioChunk> {
        let mut receiver = self.receiver.lock().await;
        
        if receiver.is_none() {
            let device_id = self.device_id.lock().await.clone();
            let mut capture = self.capture.lock().await;
            let rx = capture.start_input_capture(device_id.as_deref())?;
            *receiver = Some(rx);
        }

        receiver
            .as_mut()
            .unwrap()
            .recv()
            .await
            .ok_or_else(|| Error::CaptureError("Channel closed".to_string()))
    }

    async fn stop(&self) -> Result<()> {
        let mut capture = self.capture.lock().await;
        capture.stop()?;
        *self.receiver.lock().await = None;
        Ok(())
    }

    async fn list_devices(&self) -> Result<Vec<AudioDevice>> {
        // System audio capture typically uses loopback devices
        // On macOS: BlackHole or similar virtual audio devices
        // On Windows: Stereo Mix or WASAPI loopback
        // On Linux: PulseAudio/PipeWire monitor sources
        super::capture::AudioCapture::list_input_devices()
    }

    async fn select_device(&self, device_id: &str) -> Result<()> {
        *self.device_id.lock().await = Some(device_id.to_string());
        Ok(())
    }
}

/// Microphone audio source
pub struct MicrophoneSource {
    device_id: Arc<Mutex<Option<String>>>,
    capture: Arc<Mutex<super::capture::AudioCapture>>,
    receiver: Arc<Mutex<Option<mpsc::Receiver<AudioChunk>>>>,
}

impl MicrophoneSource {
    /// Create a new microphone source
    pub fn new() -> Self {
        use super::StreamConfig;
        Self {
            device_id: Arc::new(Mutex::new(None)),
            capture: Arc::new(Mutex::new(super::capture::AudioCapture::new(
                StreamConfig::default(),
            ))),
            receiver: Arc::new(Mutex::new(None)),
        }
    }
}

impl Default for MicrophoneSource {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AudioSource for MicrophoneSource {
    async fn initialize(&self) -> Result<()> {
        Ok(())
    }

    async fn capture(&self) -> Result<AudioChunk> {
        let mut receiver = self.receiver.lock().await;
        
        if receiver.is_none() {
            let device_id = self.device_id.lock().await.clone();
            let mut capture = self.capture.lock().await;
            let rx = capture.start_input_capture(device_id.as_deref())?;
            *receiver = Some(rx);
        }

        receiver
            .as_mut()
            .unwrap()
            .recv()
            .await
            .ok_or_else(|| Error::CaptureError("Channel closed".to_string()))
    }

    async fn stop(&self) -> Result<()> {
        let mut capture = self.capture.lock().await;
        capture.stop()?;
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
    chunks: Arc<Mutex<Vec<AudioChunk>>>,
    position: Arc<Mutex<usize>>,
}

impl FileSource {
    /// Create a new file source from a WAV file
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            chunks: Arc::new(Mutex::new(Vec::new())),
            position: Arc::new(Mutex::new(0)),
        }
    }

    /// Load audio from WAV file
    async fn load(&self) -> Result<()> {
        use hound::WavReader;
        use std::fs::File;
        use std::io::BufReader;

        let file = File::open(&self.path)?;
        let reader = BufReader::new(file);
        let mut wav_reader = WavReader::new(reader).map_err(|e| Error::Io(e.into()))?;

        let spec = wav_reader.spec();
        let sample_rate = spec.sample_rate;
        let channels = spec.channels;

        // Read samples based on format
        let samples: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Float => wav_reader
                .samples::<f32>()
                .filter_map(|s| s.ok())
                .collect(),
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
        let mut position = self.position.lock().await;
        let chunks = self.chunks.lock().await;

        if *position >= chunks.len() {
            // Loop back to beginning
            *position = 0;
        }

        let chunk = chunks.get(*position).cloned().ok_or_else(|| {
            Error::CaptureError("No audio chunks available".to_string())
        })?;

        *position += 1;

        // Simulate real-time capture delay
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
            name: self.path.file_stem().unwrap_or_default().to_string_lossy().to_string(),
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
    tab_id: Arc<Mutex<Option<String>>>,
    chunks: Arc<Mutex<Vec<AudioChunk>>>,
}

impl BrowserTabSource {
    /// Create a new browser tab source
    pub fn new() -> Self {
        Self {
            tab_id: Arc::new(Mutex::new(None)),
            chunks: Arc::new(Mutex::new(Vec::new())),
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
        // Browser tab audio is pushed from the extension
        Ok(())
    }

    async fn capture(&self) -> Result<AudioChunk> {
        // Wait for chunks to be pushed from browser extension
        let mut interval = interval(Duration::from_millis(10));
        
        loop {
            interval.tick().await;
            
            let mut chunks = self.chunks.lock().await;
            if !chunks.is_empty() {
                return Ok(chunks.remove(0));
            }
        }
    }

    async fn stop(&self) -> Result<()> {
        self.chunks.lock().await.clear();
        Ok(())
    }

    async fn list_devices(&self) -> Result<Vec<AudioDevice>> {
        // Browser tabs would be enumerated by the extension
        Ok(vec![])
    }

    async fn select_device(&self, device_id: &str) -> Result<()> {
        *self.tab_id.lock().await = Some(device_id.to_string());
        Ok(())
    }
}
