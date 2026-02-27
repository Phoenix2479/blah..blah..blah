//! Native Messaging Host for browser extension communication.
//!
//! Implements the Chrome/Firefox Native Messaging protocol:
//! - Read: 4-byte little-endian length prefix + JSON payload from stdin
//! - Write: 4-byte little-endian length prefix + JSON payload to stdout
//!
//! Messages:
//!   Extension → Host:
//!     { "type": "transcribe", "audio": [f32...], "sampleRate": 16000, "sourceLang": "auto", "targetLang": "es" }
//!     { "type": "ping" }
//!     { "type": "get_status" }
//!
//!   Host → Extension:
//!     { "type": "translation", "original": "...", "translated": "...", "sourceLang": "en", "targetLang": "es", "confidence": 0.95 }
//!     { "type": "transcription", "text": "...", "language": "en" }
//!     { "type": "error", "message": "..." }
//!     { "type": "pong", "version": "0.1.0" }
//!     { "type": "status", "ready": true, "hasWhisper": true, "hasNllb": false }

use std::io;
use tracing::{debug, error, info};

mod handler;
mod protocol;

use protocol::{read_message, write_message};

fn main() {
    // Initialize logging to stderr (stdout is reserved for native messaging)
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    info!("bbb-native-host v{} starting", env!("CARGO_PKG_VERSION"));

    // Create async runtime for pipeline operations
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to create tokio runtime");

    // Initialize handler with pipeline components
    let handler = rt.block_on(async { handler::Handler::new().await });

    // Main message loop
    loop {
        match read_message(&mut io::stdin().lock()) {
            Ok(msg) => {
                debug!("Received: {}", msg.msg_type);
                let response = rt.block_on(async { handler.handle(&msg).await });
                if let Err(e) = write_message(&mut io::stdout().lock(), &response) {
                    error!("Failed to write response: {}", e);
                    break;
                }
            }
            Err(e) => {
                // EOF means extension disconnected — exit cleanly
                if e.kind() == io::ErrorKind::UnexpectedEof {
                    info!("Extension disconnected, shutting down");
                    break;
                }
                error!("Failed to read message: {}", e);
                break;
            }
        }
    }
}
