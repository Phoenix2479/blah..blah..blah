//! # bbb-core
//!
//! Core pipeline logic for blah..blah..blah voice translation system.
//!
//! This crate provides the main translation pipeline that orchestrates
//! audio capture, transcription, translation, and text-to-speech.

pub mod error;
pub mod pipeline;
pub mod streaming;
pub mod types;

pub mod plugin;
pub mod plugins;

#[cfg(feature = "wasm-plugins")]
pub mod wasm_plugin;

pub mod conversation;
pub mod gpu;

pub use error::{Error, Result};
pub use pipeline::{Pipeline, PipelineBuilder, PipelineConfig};
pub use streaming::{StreamingConfig, StreamingEvent, StreamingTranscriber};
pub use types::*;

pub use plugin::{Plugin, PluginCapability, PluginManager, PluginManifest};

/// Re-export commonly used types
pub mod prelude {
    pub use crate::conversation::{ConversationEvent, ConversationPipeline, Speaker};
    pub use crate::gpu::GpuManager;
    pub use crate::pipeline::BufferStrategy;
    pub use crate::plugin::{Plugin, PluginCapability, PluginManager, PluginManifest};
    pub use crate::streaming::{StreamingConfig, StreamingEvent, StreamingTranscriber};
    pub use crate::{
        BufferMode, Error, Language, OutputMode, Pipeline, PipelineConfig, Result,
        SubscriptionTier, Translation,
    };
    pub use bbb_audio::{AudioChunk, AudioSource};
    pub use bbb_transcribe::{Transcriber, Transcription};
    pub use bbb_translate::{Translation as TranslationResult, Translator};
    pub use bbb_tts::{TextToSpeech, TtsVoice};
}

/// Version of the core library
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
