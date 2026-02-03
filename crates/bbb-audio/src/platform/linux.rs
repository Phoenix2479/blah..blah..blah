//! Linux-specific audio capture

use crate::{AudioChunk, AudioDevice, AudioSource, Error, Result};
use async_trait::async_trait;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct LinuxAudioSource {
    device_id: Arc<Mutex<Option<String>>>,
    is_capturing: Arc<Mutex<bool>>,
}

impl LinuxAudioSource {
    pub fn new() -> Self {
        Self {
            device_id: Arc::new(Mutex::new(None)),
            is_capturing: Arc::new(Mutex::new(false)),
        }
    }

    pub fn get_devices() -> Result<Vec<AudioDevice>> {
        Ok(vec![
            AudioDevice {
                id: "pulse-monitor".to_string(),
                name: "Monitor of Built-in Audio".to_string(),
                description: Some("PulseAudio monitor".to_string()),
                is_input: true,
                is_output: false,
                sample_rates: vec![44100, 48000],
                default_sample_rate: 48000,
            },
        ])
    }
}

impl Default for LinuxAudioSource {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AudioSource for LinuxAudioSource {
    async fn initialize(&self) -> Result<()> {
        Ok(())
    }

    async fn capture(&self) -> Result<AudioChunk> {
        Ok(AudioChunk::new(vec![0.0f32; 1600], 16000, 1))
    }

    async fn stop(&self) -> Result<()> {
        *self.is_capturing.lock().await = false;
        Ok(())
    }

    async fn list_devices(&self) -> Result<Vec<AudioDevice>> {
        Self::get_devices()
    }

    async fn select_device(&self, device_id: &str) -> Result<()> {
        *self.device_id.lock().await = Some(device_id.to_string());
        Ok(())
    }
}

pub fn setup_instructions() -> String {
    "Linux: PipeWire or PulseAudio should work automatically".to_string()
}
