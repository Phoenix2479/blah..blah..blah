//! Built-in plugins for the translation pipeline

pub mod profanity_filter;
pub mod srt_export;
pub mod terminology_override;

#[cfg(feature = "websocket")]
pub mod websocket_server;
