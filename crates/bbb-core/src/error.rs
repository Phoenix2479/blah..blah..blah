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
}
