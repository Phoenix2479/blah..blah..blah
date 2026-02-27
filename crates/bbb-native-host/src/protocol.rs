//! Native Messaging protocol implementation.
//!
//! Chrome/Firefox native messaging uses:
//! - 4-byte little-endian message length prefix
//! - UTF-8 JSON payload
//! - Max message size: 1MB (Chrome) / 1MB (Firefox)

use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};

const MAX_MESSAGE_SIZE: u32 = 1_048_576; // 1MB

/// Incoming message from the browser extension
#[derive(Debug, Deserialize)]
pub struct IncomingMessage {
    #[serde(rename = "type")]
    pub msg_type: String,

    /// Audio samples as f32 array (for "transcribe" messages)
    #[serde(default)]
    pub audio: Vec<f32>,

    /// Sample rate of the audio
    #[serde(default = "default_sample_rate")]
    #[serde(rename = "sampleRate")]
    pub sample_rate: u32,

    /// Source language code
    #[serde(default = "default_auto")]
    #[serde(rename = "sourceLang")]
    pub source_lang: String,

    /// Target language code
    #[serde(default = "default_en")]
    #[serde(rename = "targetLang")]
    pub target_lang: String,
}

fn default_sample_rate() -> u32 {
    16000
}
fn default_auto() -> String {
    "auto".to_string()
}
fn default_en() -> String {
    "en".to_string()
}

/// Outgoing message to the browser extension
#[derive(Debug, Serialize)]
pub struct OutgoingMessage {
    #[serde(rename = "type")]
    pub msg_type: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub original: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub translated: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "sourceLang")]
    pub source_lang: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "targetLang")]
    pub target_lang: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ready: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "hasWhisper")]
    pub has_whisper: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "hasNllb")]
    pub has_nllb: Option<bool>,
}

impl OutgoingMessage {
    pub fn translation(
        original: String,
        translated: String,
        source_lang: String,
        target_lang: String,
        confidence: f32,
    ) -> Self {
        Self {
            msg_type: "translation".to_string(),
            original: Some(original),
            translated: Some(translated),
            source_lang: Some(source_lang),
            target_lang: Some(target_lang),
            confidence: Some(confidence),
            ..Self::empty()
        }
    }

    pub fn transcription(text: String, language: String) -> Self {
        Self {
            msg_type: "transcription".to_string(),
            text: Some(text),
            source_lang: Some(language),
            ..Self::empty()
        }
    }

    pub fn error(message: String) -> Self {
        Self {
            msg_type: "error".to_string(),
            message: Some(message),
            ..Self::empty()
        }
    }

    pub fn pong() -> Self {
        Self {
            msg_type: "pong".to_string(),
            version: Some(env!("CARGO_PKG_VERSION").to_string()),
            ..Self::empty()
        }
    }

    pub fn status(ready: bool, has_whisper: bool, has_nllb: bool) -> Self {
        Self {
            msg_type: "status".to_string(),
            ready: Some(ready),
            has_whisper: Some(has_whisper),
            has_nllb: Some(has_nllb),
            ..Self::empty()
        }
    }

    fn empty() -> Self {
        Self {
            msg_type: String::new(),
            original: None,
            translated: None,
            text: None,
            source_lang: None,
            target_lang: None,
            confidence: None,
            message: None,
            version: None,
            ready: None,
            has_whisper: None,
            has_nllb: None,
        }
    }
}

/// Read a native messaging message from the given reader.
///
/// Protocol: 4-byte LE length + JSON payload
pub fn read_message(reader: &mut impl Read) -> io::Result<IncomingMessage> {
    // Read 4-byte length prefix
    let mut len_bytes = [0u8; 4];
    reader.read_exact(&mut len_bytes)?;
    let len = u32::from_le_bytes(len_bytes);

    if len == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Zero-length message",
        ));
    }

    if len > MAX_MESSAGE_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "Message too large: {} bytes (max {})",
                len, MAX_MESSAGE_SIZE
            ),
        ));
    }

    // Read JSON payload
    let mut buf = vec![0u8; len as usize];
    reader.read_exact(&mut buf)?;

    serde_json::from_slice(&buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Write a native messaging message to the given writer.
pub fn write_message(writer: &mut impl Write, msg: &OutgoingMessage) -> io::Result<()> {
    let json =
        serde_json::to_vec(msg).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    let len = json.len() as u32;
    writer.write_all(&len.to_le_bytes())?;
    writer.write_all(&json)?;
    writer.flush()?;

    Ok(())
}
