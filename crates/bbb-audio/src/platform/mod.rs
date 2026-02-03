//! Platform-specific audio implementations

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "linux")]
pub mod linux;

pub fn get_setup_instructions() -> String {
    #[cfg(target_os = "macos")]
    return macos::setup_instructions();
    
    #[cfg(target_os = "windows")]
    return windows::setup_instructions();
    
    #[cfg(target_os = "linux")]
    return linux::setup_instructions();
    
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    return "Platform not supported".to_string();
}
