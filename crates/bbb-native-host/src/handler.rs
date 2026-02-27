//! Message handler — processes incoming messages through the translation pipeline.

use crate::protocol::{IncomingMessage, OutgoingMessage};
use bbb_audio::AudioChunk;
use bbb_transcribe::{StubTranscriber, Transcriber, WhisperTranscriber};
use bbb_translate::{NllbTranslator, StubTranslator, Translator};
use bbb_types::Language;
use std::sync::Arc;
use tracing::{error, info, warn};

pub struct Handler {
    transcriber: Arc<dyn Transcriber>,
    translator: Arc<dyn Translator>,
    whisper_available: bool,
    nllb_available: bool,
}

impl Handler {
    pub async fn new() -> Self {
        // Try to initialize real providers, fall back to stubs
        let whisper = WhisperTranscriber::with_defaults();
        let (transcriber, whisper_available): (Arc<dyn Transcriber>, bool) =
            if whisper.model_exists() {
                info!("Native host: Whisper model found");
                (Arc::new(whisper), true)
            } else {
                warn!("Native host: No Whisper model, using stub");
                (
                    Arc::new(StubTranscriber::new(
                        "[No Whisper model]".to_string(),
                        Language::En,
                    )),
                    false,
                )
            };

        let nllb = NllbTranslator::with_defaults();
        let (translator, nllb_available): (Arc<dyn Translator>, bool) = if nllb.model_exists() {
            info!("Native host: NLLB model found");
            (Arc::new(nllb), true)
        } else {
            warn!("Native host: No NLLB model, using stub");
            (Arc::new(StubTranslator::new("Stub", "[no model]")), false)
        };

        Self {
            transcriber,
            translator,
            whisper_available,
            nllb_available,
        }
    }

    pub async fn handle(&self, msg: &IncomingMessage) -> OutgoingMessage {
        match msg.msg_type.as_str() {
            "ping" => OutgoingMessage::pong(),

            "get_status" => {
                OutgoingMessage::status(true, self.whisper_available, self.nllb_available)
            }

            "transcribe" => self.handle_transcribe(msg).await,

            other => OutgoingMessage::error(format!("Unknown message type: {}", other)),
        }
    }

    async fn handle_transcribe(&self, msg: &IncomingMessage) -> OutgoingMessage {
        if msg.audio.is_empty() {
            return OutgoingMessage::error("No audio data provided".to_string());
        }

        // Build AudioChunk from the incoming samples
        let chunk = AudioChunk::new(msg.audio.clone(), msg.sample_rate, 1);

        // Transcribe
        let transcription = match self.transcriber.transcribe(&chunk).await {
            Ok(t) => t,
            Err(e) => {
                error!("Transcription failed: {}", e);
                return OutgoingMessage::error(format!("Transcription failed: {}", e));
            }
        };

        if transcription.text.trim().is_empty() {
            return OutgoingMessage::transcription(String::new(), "".to_string());
        }

        // Parse languages
        let source_lang = parse_language(&msg.source_lang);
        let target_lang = parse_language(&msg.target_lang);

        let effective_source = if source_lang == Language::Auto {
            transcription.language.clone()
        } else {
            source_lang
        };

        // Translate
        match self
            .translator
            .translate(&transcription.text, &effective_source, &target_lang)
            .await
        {
            Ok(translation) => OutgoingMessage::translation(
                transcription.text,
                translation.text,
                effective_source.as_code(),
                target_lang.as_code(),
                translation.confidence,
            ),
            Err(e) => {
                error!("Translation failed: {}", e);
                OutgoingMessage::error(format!("Translation failed: {}", e))
            }
        }
    }
}

fn parse_language(code: &str) -> Language {
    match code {
        "auto" => Language::Auto,
        "en" => Language::En,
        "es" => Language::Es,
        "fr" => Language::Fr,
        "de" => Language::De,
        "it" => Language::It,
        "pt" => Language::Pt,
        "ru" => Language::Ru,
        "zh" => Language::Zh,
        "ja" => Language::Ja,
        "ko" => Language::Ko,
        "ar" => Language::Ar,
        "hi" => Language::Hi,
        "nl" => Language::Nl,
        "pl" => Language::Pl,
        "tr" => Language::Tr,
        "vi" => Language::Vi,
        "th" => Language::Th,
        "id" => Language::Id,
        other => Language::Other(other.to_string()),
    }
}
