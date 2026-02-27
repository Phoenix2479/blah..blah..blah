//! macOS system audio capture
//!
//! Strategy:
//! 1. Preferred: ScreenCaptureKit (macOS 13+) — not yet implemented, requires objc bridging
//! 2. Fallback: BlackHole virtual audio device via cpal
//!
//! For now, we detect BlackHole (or similar virtual audio devices) in the cpal
//! input device list and capture from it. Users must install BlackHole and configure
//! a Multi-Output Device in Audio MIDI Setup.

use crate::{AudioDevice, Error, Result};
use cpal::traits::{DeviceTrait, HostTrait};
use serde::Serialize;

/// Known virtual audio device names on macOS
const LOOPBACK_DEVICE_NAMES: &[&str] = &[
    "BlackHole 2ch",
    "BlackHole 16ch",
    "BlackHole",
    "Soundflower (2ch)",
    "Soundflower (64ch)",
    "Loopback Audio",
];

/// Diagnostic status for macOS system audio capture
#[derive(Debug, Clone, Serialize)]
pub struct SystemAudioStatus {
    /// Whether a loopback device was found
    pub loopback_available: bool,
    /// Name of the loopback device, if found
    pub loopback_device_name: Option<String>,
    /// All input devices detected on this system
    pub available_input_devices: Vec<String>,
    /// Whether ScreenCaptureKit is available (macOS 13+)
    pub screencapturekit_available: bool,
    /// macOS version string
    pub macos_version: Option<String>,
    /// Setup instructions for the user
    pub setup_instructions: String,
}

/// Get the macOS version by running `sw_vers -productVersion`
pub fn get_macos_version() -> Option<String> {
    std::process::Command::new("sw_vers")
        .arg("-productVersion")
        .output()
        .ok()
        .and_then(|out| {
            if out.status.success() {
                String::from_utf8(out.stdout)
                    .ok()
                    .map(|s| s.trim().to_string())
            } else {
                None
            }
        })
}

/// Check if ScreenCaptureKit is available (requires macOS 13.0+)
pub fn is_screencapturekit_available() -> bool {
    get_macos_version()
        .and_then(|v| {
            v.split('.')
                .next()
                .and_then(|major| major.parse::<u32>().ok())
        })
        .map(|major| major >= 13)
        .unwrap_or(false)
}

/// Find a loopback-capable input device on macOS
pub fn find_loopback_device() -> Result<Option<cpal::Device>> {
    let host = cpal::default_host();
    let devices = host
        .input_devices()
        .map_err(|e| Error::InitializationFailed(format!("Failed to list devices: {}", e)))?;

    let mut all_device_names = Vec::new();

    for device in devices {
        if let Ok(name) = device.name() {
            all_device_names.push(name.clone());
            let name_lower = name.to_lowercase();
            for known in LOOPBACK_DEVICE_NAMES {
                if name_lower.contains(&known.to_lowercase()) {
                    tracing::info!("Found macOS loopback device: {}", name);
                    return Ok(Some(device));
                }
            }
        }
    }

    tracing::warn!(
        "No loopback audio device found. Detected input devices: [{}]. \
         Install BlackHole for system audio capture: brew install blackhole-2ch",
        all_device_names.join(", ")
    );

    Ok(None)
}

/// List available loopback devices
pub fn get_loopback_devices() -> Result<Vec<AudioDevice>> {
    let host = cpal::default_host();
    let devices = host
        .input_devices()
        .map_err(|e| Error::InitializationFailed(e.to_string()))?;

    let mut result = Vec::new();
    for device in devices {
        if let Ok(name) = device.name() {
            let is_loopback = LOOPBACK_DEVICE_NAMES
                .iter()
                .any(|known| name.to_lowercase().contains(&known.to_lowercase()));

            if is_loopback {
                let default_rate = device
                    .default_input_config()
                    .map(|c| c.sample_rate().0)
                    .unwrap_or(48000);

                result.push(AudioDevice {
                    id: name.clone(),
                    name: name.clone(),
                    description: Some("Virtual audio loopback device".to_string()),
                    is_input: true,
                    is_output: false,
                    sample_rates: vec![44100, 48000, 96000],
                    default_sample_rate: default_rate,
                });
            }
        }
    }

    Ok(result)
}

/// Get comprehensive system audio status for diagnostics
pub fn get_system_audio_status() -> SystemAudioStatus {
    let macos_version = get_macos_version();
    let sck_available = is_screencapturekit_available();

    let host = cpal::default_host();
    let available_input_devices: Vec<String> = host
        .input_devices()
        .map(|devs| devs.filter_map(|d| d.name().ok()).collect())
        .unwrap_or_default();

    let loopback_result = find_loopback_device();
    let (loopback_available, loopback_device_name) = match &loopback_result {
        Ok(Some(device)) => (true, device.name().ok()),
        _ => (false, None),
    };

    let instructions = setup_instructions();

    SystemAudioStatus {
        loopback_available,
        loopback_device_name,
        available_input_devices,
        screencapturekit_available: sck_available,
        macos_version,
        setup_instructions: instructions,
    }
}

pub fn setup_instructions() -> String {
    let version_info = get_macos_version()
        .map(|v| format!("Detected macOS {}", v))
        .unwrap_or_else(|| "Could not detect macOS version".to_string());
    let sck_note = if is_screencapturekit_available() {
        "ScreenCaptureKit is available on this system (macOS 13+). \
         Native system audio capture will be supported in a future update."
    } else {
        "ScreenCaptureKit is NOT available (requires macOS 13+). \
         You must use a virtual audio device."
    };

    format!(
        "macOS System Audio Capture Setup\n\
         ================================\n\
         {version_info}\n\
         {sck_note}\n\n\
         Option 1: Install BlackHole (recommended)\n\
         ------------------------------------------\n\
         1. Install via Homebrew:\n\
         \n\
         \x20  brew install blackhole-2ch\n\
         \n\
         2. Open Audio MIDI Setup (Applications > Utilities > Audio MIDI Setup)\n\
         3. Click the '+' button in the bottom-left corner\n\
         4. Select 'Create Multi-Output Device'\n\
         5. Check both your speakers/headphones AND 'BlackHole 2ch'\n\
         6. Right-click the Multi-Output Device and select 'Use This Device For Sound Output'\n\
         7. In blah..blah..blah, select 'BlackHole 2ch' as the input device\n\n\
         Option 2: Download BlackHole directly\n\
         -------------------------------------\n\
         Visit: https://existential.audio/blackhole/\n\
         Download the 2-channel version and follow the installer.\n\
         Then follow steps 2-7 above.\n\n\
         Troubleshooting\n\
         ---------------\n\
         - If BlackHole doesn't appear, restart your Mac after installation\n\
         - Make sure 'BlackHole 2ch' is checked in the Multi-Output Device\n\
         - System volume controls won't work with Multi-Output Device — \
         use individual app volume or the menu bar volume slider"
    )
}
