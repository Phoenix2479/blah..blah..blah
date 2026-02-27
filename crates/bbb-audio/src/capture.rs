//! Audio capture implementation using cpal

use crate::{AudioChunk, AudioDevice, Error, Result, StreamConfig};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use tokio::sync::mpsc;

/// Audio capture manager
pub struct AudioCapture {
    #[allow(dead_code)]
    config: StreamConfig,
    device: Option<cpal::Device>,
    stream: Option<cpal::Stream>,
    sender: Option<mpsc::Sender<AudioChunk>>,
}

// SAFETY: AudioCapture is only accessed behind a tokio::sync::Mutex in all usage sites.
// cpal::Stream and cpal::Device contain raw pointers internally but the Mutex
// ensures no concurrent access occurs.
unsafe impl Send for AudioCapture {}
unsafe impl Sync for AudioCapture {}

impl AudioCapture {
    /// Create a new audio capture instance
    pub fn new(config: StreamConfig) -> Self {
        Self {
            config,
            device: None,
            stream: None,
            sender: None,
        }
    }

    /// List all available input devices
    pub fn list_input_devices() -> Result<Vec<AudioDevice>> {
        let host = cpal::default_host();
        let devices = host.input_devices().map_err(|e| {
            Error::InitializationFailed(format!("Failed to list input devices: {}", e))
        })?;

        let mut result = Vec::new();
        for device in devices {
            if let Ok(info) = Self::device_to_info(&device, true, false) {
                result.push(info);
            }
        }

        Ok(result)
    }

    /// List all available output devices
    pub fn list_output_devices() -> Result<Vec<AudioDevice>> {
        let host = cpal::default_host();
        let devices = host.output_devices().map_err(|e| {
            Error::InitializationFailed(format!("Failed to list output devices: {}", e))
        })?;

        let mut result = Vec::new();
        for device in devices {
            if let Ok(info) = Self::device_to_info(&device, false, true) {
                result.push(info);
            }
        }

        Ok(result)
    }

    /// Get default input device
    pub fn default_input_device() -> Result<cpal::Device> {
        let host = cpal::default_host();
        host.default_input_device()
            .ok_or_else(|| Error::DeviceNotFound("No default input device".to_string()))
    }

    /// Get default output device
    pub fn default_output_device() -> Result<cpal::Device> {
        let host = cpal::default_host();
        host.default_output_device()
            .ok_or_else(|| Error::DeviceNotFound("No default output device".to_string()))
    }

    /// Start capturing from input device
    pub fn start_input_capture(
        &mut self,
        device_id: Option<&str>,
    ) -> Result<mpsc::Receiver<AudioChunk>> {
        let host = cpal::default_host();

        let device = match device_id {
            Some(id) => {
                // Find device by name (simplified - in production, use proper ID matching)
                host.input_devices()
                    .map_err(|e| Error::DeviceNotFound(e.to_string()))?
                    .find(|d| d.name().map(|n| n == id).unwrap_or(false))
                    .ok_or_else(|| Error::DeviceNotFound(id.to_string()))?
            }
            None => Self::default_input_device()?,
        };

        self.start_capture(device, true)
    }

    /// Start capturing audio
    fn start_capture(
        &mut self,
        device: cpal::Device,
        is_input: bool,
    ) -> Result<mpsc::Receiver<AudioChunk>> {
        let config = if is_input {
            device.default_input_config()
        } else {
            device.default_output_config()
        }
        .map_err(|e| Error::InitializationFailed(e.to_string()))?;

        let _sample_rate = config.sample_rate().0;
        let _channels = config.channels();

        let (tx, rx) = mpsc::channel(100);
        let sender = tx.clone();

        let _err_fn = |err: cpal::StreamError| eprintln!("Stream error: {}", err);

        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => self.build_stream::<f32>(&device, &config, sender),
            cpal::SampleFormat::I16 => self.build_stream::<i16>(&device, &config, sender),
            cpal::SampleFormat::U16 => self.build_stream::<u16>(&device, &config, sender),
            _ => Err(Error::UnsupportedFormat(format!(
                "{:?}",
                config.sample_format()
            ))),
        }?;

        stream
            .play()
            .map_err(|e| Error::CaptureError(e.to_string()))?;

        self.device = Some(device);
        self.stream = Some(stream);
        self.sender = Some(tx);

        Ok(rx)
    }

    /// Build audio stream for a specific sample format
    fn build_stream<T>(
        &self,
        device: &cpal::Device,
        config: &cpal::SupportedStreamConfig,
        sender: mpsc::Sender<AudioChunk>,
    ) -> Result<cpal::Stream>
    where
        T: cpal::SizedSample + Send + 'static,
        f32: From<T>,
    {
        let sample_rate = config.sample_rate().0;
        let channels = config.channels();

        let stream_config = cpal::StreamConfig {
            channels,
            sample_rate: config.sample_rate(),
            buffer_size: cpal::BufferSize::Default,
        };

        let stream = device
            .build_input_stream(
                &stream_config,
                move |data: &[T], _: &cpal::InputCallbackInfo| {
                    let samples: Vec<f32> = data.iter().map(|&s| f32::from(s)).collect();
                    let chunk = AudioChunk::new(samples, sample_rate, channels);
                    let _ = sender.try_send(chunk);
                },
                |err| eprintln!("Stream error: {}", err),
                None,
            )
            .map_err(|e| Error::InitializationFailed(e.to_string()))?;

        Ok(stream)
    }

    /// Stop capturing
    pub fn stop(&mut self) -> Result<()> {
        if let Some(stream) = self.stream.take() {
            stream
                .pause()
                .map_err(|e| Error::CaptureError(e.to_string()))?;
        }
        self.device = None;
        self.sender = None;
        Ok(())
    }

    /// Convert cpal device to our AudioDevice info
    fn device_to_info(
        device: &cpal::Device,
        is_input: bool,
        is_output: bool,
    ) -> Result<AudioDevice> {
        let name = device
            .name()
            .map_err(|e| Error::CaptureError(e.to_string()))?;

        let mut sample_rates = Vec::new();
        if is_input {
            let configs = device
                .supported_input_configs()
                .map_err(|e| Error::CaptureError(e.to_string()))?;
            for config in configs {
                sample_rates.push(config.min_sample_rate().0);
                sample_rates.push(config.max_sample_rate().0);
            }
        } else {
            let configs = device
                .supported_output_configs()
                .map_err(|e| Error::CaptureError(e.to_string()))?;
            for config in configs {
                sample_rates.push(config.min_sample_rate().0);
                sample_rates.push(config.max_sample_rate().0);
            }
        }
        sample_rates.sort_unstable();
        sample_rates.dedup();

        let default_config = if is_input {
            device.default_input_config()
        } else {
            device.default_output_config()
        }
        .map_err(|e| Error::CaptureError(e.to_string()))?;

        Ok(AudioDevice {
            id: name.clone(),
            name,
            description: None,
            is_input,
            is_output,
            sample_rates,
            default_sample_rate: default_config.sample_rate().0,
        })
    }
}

impl Drop for AudioCapture {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
