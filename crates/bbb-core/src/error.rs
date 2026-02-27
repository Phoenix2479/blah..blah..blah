//! Error types for the core pipeline

use thiserror::Error;

/// Result type alias for core operations
pub type Result<T> = std::result::Result<T, Error>;

/// Errors that can occur in the translation pipeline
#[derive(Error, Debug)]
pub enum Error {
    #[error("Audio error: {0}")]
    Audio(#[from] bbb_audio::Error),

    #[error("Transcription error: {0}")]
    Transcription(#[from] bbb_transcribe::Error),

    #[error("Translation error: {0}")]
    Translation(#[from] bbb_translate::Error),

    #[error("TTS error: {0}")]
    Tts(#[from] bbb_tts::Error),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Pipeline not initialized")]
    NotInitialized,

    #[error("Pipeline already running")]
    AlreadyRunning,

    #[error("Invalid language pair: {from} -> {to}")]
    InvalidLanguagePair { from: String, to: String },

    #[error("Provider not available: {0}")]
    ProviderNotAvailable(String),

    #[error("Subscription required for feature: {0}")]
    SubscriptionRequired(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Channel closed")]
    ChannelClosed,

    #[error("Plugin error in '{plugin}': {message}")]
    Plugin { plugin: String, message: String },

    #[error("GPU error: {0}")]
    Gpu(String),

    #[error("Export error: {0}")]
    Export(String),

    #[error("Streaming error: {0}")]
    Streaming(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let e = Error::Config("bad value".to_string());
        assert_eq!(e.to_string(), "Configuration error: bad value");
    }

    #[test]
    fn test_error_already_running() {
        let e = Error::AlreadyRunning;
        assert_eq!(e.to_string(), "Pipeline already running");
    }

    #[test]
    fn test_error_subscription_required() {
        let e = Error::SubscriptionRequired("Cloud APIs".to_string());
        assert!(e.to_string().contains("Cloud APIs"));
    }

    #[test]
    fn test_error_invalid_language_pair() {
        let e = Error::InvalidLanguagePair {
            from: "en".to_string(),
            to: "xx".to_string(),
        };
        assert!(e.to_string().contains("en"));
        assert!(e.to_string().contains("xx"));
    }
}
