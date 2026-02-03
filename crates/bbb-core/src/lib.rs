//! # bbb-core
//!
//! Core pipeline logic for blah..blah..blah voice translation system.
//!
//! This crate provides the main translation pipeline that orchestrates
//! audio capture, transcription, translation, and text-to-speech.

pub mod error;
pub mod pipeline;
pub mod types;

pub use error::{Error, Result};
pub use pipeline::{Pipeline, PipelineBuilder, PipelineConfig};
pub use types::*;

/// Re-export commonly used types
pub mod prelude {
    pub use crate::{
        BufferMode, Error, Language, OutputMode, Pipeline, PipelineConfig, Result, SubscriptionTier,
        Translation,
    };
    pub use bbb_audio::{AudioChunk, AudioSource};
    pub use bbb_transcribe::{Transcriber, Transcription};
    pub use bbb_translate::{Translation as TranslationResult, Translator};
    pub use bbb_tts::{TextToSpeech, TtsVoice};
}

/// Version of the core library
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
