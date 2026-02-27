//! Windows system audio capture via WASAPI loopback
//!
//! On Windows, cpal supports WASAPI which can capture audio from output devices
//! using the loopback flag. We enumerate output devices and open them as
//! loopback capture sources.

use crate::{AudioDevice, Error, Result};
use cpal::traits::{DeviceTrait, HostTrait};

/// Find a loopback-capable device on Windows
///
/// On Windows with WASAPI, any output device can be used for loopback capture.
/// We return the default output device.
pub fn find_loopback_device() -> Result<Option<cpal::Device>> {
    let host = cpal::default_host();

    // On Windows, the default output device supports loopback
    match host.default_output_device() {
        Some(device) => {
            if let Ok(name) = device.name() {
                tracing::info!("Found Windows loopback device: {}", name);
            }
            Ok(Some(device))
        }
        None => Ok(None),
    }
}

/// List available loopback devices (all output devices on Windows)
pub fn get_loopback_devices() -> Result<Vec<AudioDevice>> {
    let host = cpal::default_host();
    let devices = host
        .output_devices()
        .map_err(|e| Error::InitializationFailed(e.to_string()))?;

    let mut result = Vec::new();
    for device in devices {
        if let Ok(name) = device.name() {
            let default_rate = device
                .default_output_config()
                .map(|c| c.sample_rate().0)
                .unwrap_or(48000);

            result.push(AudioDevice {
                id: name.clone(),
                name: format!("{} (Loopback)", name),
                description: Some("WASAPI loopback capture".to_string()),
                is_input: false,
                is_output: true,
                sample_rates: vec![44100, 48000],
                default_sample_rate: default_rate,
            });
        }
    }

    Ok(result)
}

pub fn setup_instructions() -> String {
    "Windows: WASAPI loopback capture is used automatically.\n\
     No additional setup required."
        .to_string()
}
