//! Platform-specific audio implementations

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
use crate::Error;
use crate::{AudioDevice, Result};

/// Find the best loopback/monitor device for the current platform
pub fn find_loopback_device() -> Result<Option<cpal::Device>> {
    #[cfg(target_os = "macos")]
    return macos::find_loopback_device();

    #[cfg(target_os = "windows")]
    return windows::find_loopback_device();

    #[cfg(target_os = "linux")]
    return linux::find_loopback_device();

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    return Err(Error::PlatformNotSupported(
        "System audio loopback is not supported on this platform".to_string(),
    ));
}

/// List available loopback/monitor devices for the current platform
pub fn get_loopback_devices() -> Result<Vec<AudioDevice>> {
    #[cfg(target_os = "macos")]
    return macos::get_loopback_devices();

    #[cfg(target_os = "windows")]
    return windows::get_loopback_devices();

    #[cfg(target_os = "linux")]
    return linux::get_loopback_devices();

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    return Ok(vec![]);
}

/// Get platform-specific setup instructions for system audio capture
pub fn get_setup_instructions() -> String {
    #[cfg(target_os = "macos")]
    return macos::setup_instructions();

    #[cfg(target_os = "windows")]
    return windows::setup_instructions();

    #[cfg(target_os = "linux")]
    return linux::setup_instructions();

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    return "Platform not supported for system audio capture".to_string();
}

/// Get system audio status with diagnostics for the current platform.
///
/// On macOS, returns detailed info including loopback device detection,
/// ScreenCaptureKit availability, and step-by-step setup instructions.
/// On other platforms, returns a simpler JSON-serializable status string.
pub fn get_system_audio_status() -> String {
    #[cfg(target_os = "macos")]
    {
        let status = macos::get_system_audio_status();
        serde_json::to_string_pretty(&status).unwrap_or_else(|_| format!("{:?}", status))
    }

    #[cfg(target_os = "windows")]
    {
        let loopback = find_loopback_device().ok().flatten();
        let available = loopback.is_some();
        format!(
            r#"{{"platform":"windows","loopback_available":{},"method":"WASAPI","setup_instructions":"{}"}}"#,
            available,
            windows::setup_instructions().replace('"', "\\\"")
        )
    }

    #[cfg(target_os = "linux")]
    {
        let loopback = find_loopback_device().ok().flatten();
        let available = loopback.is_some();
        format!(
            r#"{{"platform":"linux","loopback_available":{},"method":"PulseAudio/PipeWire","setup_instructions":"{}"}}"#,
            available,
            linux::setup_instructions().replace('"', "\\\"")
        )
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        r#"{"platform":"unsupported","loopback_available":false}"#.to_string()
    }
}
