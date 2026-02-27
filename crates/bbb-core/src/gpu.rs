//! GPU acceleration and execution provider management
//!
//! Auto-detects available GPU execution providers for ONNX Runtime
//! and configures sessions accordingly.

use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use tracing::{debug, info};

/// Available ONNX execution providers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionProvider {
    /// CPU execution (always available)
    Cpu,
    /// NVIDIA CUDA
    #[cfg(feature = "cuda")]
    Cuda,
    /// Apple CoreML
    #[cfg(feature = "coreml")]
    CoreMl,
    /// Microsoft DirectML
    #[cfg(feature = "directml")]
    DirectMl,
}

impl std::fmt::Display for ExecutionProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExecutionProvider::Cpu => write!(f, "CPU"),
            #[cfg(feature = "cuda")]
            ExecutionProvider::Cuda => write!(f, "CUDA"),
            #[cfg(feature = "coreml")]
            ExecutionProvider::CoreMl => write!(f, "CoreML"),
            #[cfg(feature = "directml")]
            ExecutionProvider::DirectMl => write!(f, "DirectML"),
        }
    }
}

/// Information about GPU capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuInfo {
    /// List of available execution providers
    pub available_providers: Vec<String>,
    /// Recommended provider for this system
    pub recommended_provider: String,
    /// GPU name (if detected)
    pub gpu_name: Option<String>,
    /// VRAM in megabytes (if known)
    pub vram_mb: Option<u64>,
}

/// Manages GPU detection and ONNX session configuration
pub struct GpuManager {
    info: GpuInfo,
}

impl GpuManager {
    /// Detect available GPU providers
    pub fn detect() -> Self {
        #[allow(unused_mut)]
        let mut available_providers = vec!["cpu".to_string()];
        #[allow(unused_mut)]
        let mut recommended = "cpu".to_string();
        #[allow(unused_mut)]
        let mut gpu_name: Option<String> = None;
        let vram_mb = None;

        // Probe CUDA
        #[cfg(feature = "cuda")]
        {
            if Self::probe_cuda() {
                available_providers.push("cuda".to_string());
                recommended = "cuda".to_string();
                info!("CUDA execution provider available");
            }
        }

        // Probe CoreML (macOS)
        #[cfg(feature = "coreml")]
        {
            if Self::probe_coreml() {
                available_providers.push("coreml".to_string());
                if recommended == "cpu" {
                    recommended = "coreml".to_string();
                }
                info!("CoreML execution provider available");
                gpu_name = Some("Apple Silicon GPU".to_string());
            }
        }

        // Probe DirectML (Windows)
        #[cfg(feature = "directml")]
        {
            if Self::probe_directml() {
                available_providers.push("directml".to_string());
                if recommended == "cpu" {
                    recommended = "directml".to_string();
                }
                info!("DirectML execution provider available");
            }
        }

        debug!(
            "GPU detection complete. Available: {:?}, Recommended: {}",
            available_providers, recommended
        );

        Self {
            info: GpuInfo {
                available_providers,
                recommended_provider: recommended,
                gpu_name,
                vram_mb,
            },
        }
    }

    /// Get GPU info
    pub fn info(&self) -> &GpuInfo {
        &self.info
    }

    /// Get recommended execution provider string
    pub fn recommended_provider(&self) -> &str {
        &self.info.recommended_provider
    }

    /// Check if a specific provider is available
    pub fn is_available(&self, provider: &str) -> bool {
        self.info.available_providers.iter().any(|p| p == provider)
    }

    #[cfg(feature = "cuda")]
    fn probe_cuda() -> bool {
        // Try to check if CUDA is available via ort
        // This is a best-effort probe
        debug!("Probing CUDA availability...");
        // Check for CUDA libraries
        std::env::var("CUDA_PATH").is_ok()
            || std::path::Path::new("/usr/local/cuda").exists()
            || std::path::Path::new("C:\\Program Files\\NVIDIA GPU Computing Toolkit\\CUDA")
                .exists()
    }

    #[cfg(feature = "coreml")]
    fn probe_coreml() -> bool {
        debug!("Probing CoreML availability...");
        // CoreML is available on all macOS systems
        cfg!(target_os = "macos")
    }

    #[cfg(feature = "directml")]
    fn probe_directml() -> bool {
        debug!("Probing DirectML availability...");
        // DirectML is available on Windows 10+ with compatible GPU
        cfg!(target_os = "windows")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gpu_detect_has_cpu() {
        let gpu = GpuManager::detect();
        assert!(gpu.is_available("cpu"));
        assert!(gpu.info().available_providers.contains(&"cpu".to_string()));
    }

    #[test]
    fn test_gpu_info_serialization() {
        let info = GpuInfo {
            available_providers: vec!["cpu".to_string()],
            recommended_provider: "cpu".to_string(),
            gpu_name: None,
            vram_mb: None,
        };
        let json = serde_json::to_string(&info).unwrap();
        let deserialized: GpuInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.recommended_provider, "cpu");
    }

    #[test]
    fn test_execution_provider_display() {
        assert_eq!(format!("{}", ExecutionProvider::Cpu), "CPU");
    }

    #[test]
    fn test_gpu_not_available() {
        let gpu = GpuManager::detect();
        assert!(!gpu.is_available("nonexistent_provider"));
    }
}
