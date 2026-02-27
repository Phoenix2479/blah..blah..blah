//! Linux system audio capture via PulseAudio/PipeWire monitor sources
//!
//! On Linux, PulseAudio and PipeWire expose "monitor" sources that capture
//! audio from output sinks. These appear as regular input devices with
//! ".monitor" suffix in their names.

use crate::{AudioDevice, Error, Result};
use cpal::traits::{DeviceTrait, HostTrait};

/// Find a monitor/loopback device on Linux
///
/// Looks for input devices with ".monitor" in their name, which are
/// PulseAudio/PipeWire monitor sources.
pub fn find_loopback_device() -> Result<Option<cpal::Device>> {
    let host = cpal::default_host();
    let devices = host
        .input_devices()
        .map_err(|e| Error::InitializationFailed(format!("Failed to list devices: {}", e)))?;

    // First, look for monitor sources
    for device in devices {
        if let Ok(name) = device.name() {
            if name.to_lowercase().contains(".monitor")
                || name.to_lowercase().contains("monitor of")
            {
                tracing::info!("Found Linux monitor device: {}", name);
                return Ok(Some(device));
            }
        }
    }

    // If no monitor found, look for default output device's monitor
    // PipeWire often exposes these with different naming
    let devices = host
        .input_devices()
        .map_err(|e| Error::InitializationFailed(e.to_string()))?;

    for device in devices {
        if let Ok(name) = device.name() {
            if name.to_lowercase().contains("pipewire")
                || name.to_lowercase().contains("built-in audio")
            {
                tracing::info!("Found potential Linux loopback device: {}", name);
                return Ok(Some(device));
            }
        }
    }

    Ok(None)
}

/// List available monitor/loopback devices
pub fn get_loopback_devices() -> Result<Vec<AudioDevice>> {
    let host = cpal::default_host();
    let devices = host
        .input_devices()
        .map_err(|e| Error::InitializationFailed(e.to_string()))?;

    let mut result = Vec::new();
    for device in devices {
        if let Ok(name) = device.name() {
            let is_monitor = name.to_lowercase().contains(".monitor")
                || name.to_lowercase().contains("monitor of");

            if is_monitor {
                let default_rate = device
                    .default_input_config()
                    .map(|c| c.sample_rate().0)
                    .unwrap_or(48000);

                result.push(AudioDevice {
                    id: name.clone(),
                    name: name.clone(),
                    description: Some("PulseAudio/PipeWire monitor source".to_string()),
                    is_input: true,
                    is_output: false,
                    sample_rates: vec![44100, 48000],
                    default_sample_rate: default_rate,
                });
            }
        }
    }

    Ok(result)
}

pub fn setup_instructions() -> String {
    "Linux: PipeWire or PulseAudio monitor sources are detected automatically.\n\
     If no monitor source is found, ensure PulseAudio or PipeWire is running."
        .to_string()
}
