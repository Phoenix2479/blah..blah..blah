//! Conversation mode: two speakers, two languages, bidirectional translation

use crate::error::{Error, Result};
use crate::streaming::{StreamingConfig, StreamingEvent, StreamingTranscriber};
use crate::types::Language;
use bbb_audio::AudioSource;
use bbb_transcribe::Transcriber;
use bbb_translate::Translator;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, error, info};

/// Identifies a speaker in conversation mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Speaker {
    A,
    B,
}

impl std::fmt::Display for Speaker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Speaker::A => write!(f, "Speaker A"),
            Speaker::B => write!(f, "Speaker B"),
        }
    }
}

/// Events from the conversation pipeline
#[derive(Debug, Clone)]
pub enum ConversationEvent {
    /// A translation was produced for a speaker
    Translation {
        speaker: Speaker,
        original_text: String,
        translated_text: String,
        confidence: f32,
    },
    /// Partial transcription for a speaker (still speaking)
    PartialTranscription { speaker: Speaker, text: String },
    /// Speaker voice activity changed
    SpeakerActivity { speaker: Speaker, is_speaking: bool },
    /// An error occurred on one speaker's pipeline
    Error { speaker: Speaker, message: String },
    /// Conversation started
    Started,
    /// Conversation stopped
    Stopped,
}

/// Configuration for conversation mode
#[derive(Debug, Clone)]
pub struct ConversationConfig {
    /// Language spoken by Speaker A
    pub language_a: Language,
    /// Language spoken by Speaker B
    pub language_b: Language,
    /// Audio source for Speaker A (e.g., microphone)
    pub source_a_device: Option<String>,
    /// Audio source for Speaker B (e.g., different microphone)
    pub source_b_device: Option<String>,
    /// Streaming config for VAD
    pub streaming_config: StreamingConfig,
}

impl Default for ConversationConfig {
    fn default() -> Self {
        Self {
            language_a: Language::En,
            language_b: Language::Es,
            source_a_device: None,
            source_b_device: None,
            streaming_config: StreamingConfig::default(),
        }
    }
}

/// The conversation pipeline managing two bidirectional translation streams
pub struct ConversationPipeline {
    config: ConversationConfig,
    running: Arc<RwLock<bool>>,
    event_tx: mpsc::Sender<ConversationEvent>,
    event_rx: Arc<tokio::sync::Mutex<mpsc::Receiver<ConversationEvent>>>,
}

impl ConversationPipeline {
    /// Create a new conversation pipeline
    pub fn new(config: ConversationConfig) -> Self {
        let (event_tx, event_rx) = mpsc::channel(100);
        Self {
            config,
            running: Arc::new(RwLock::new(false)),
            event_tx,
            event_rx: Arc::new(tokio::sync::Mutex::new(event_rx)),
        }
    }

    /// Start the conversation with the given audio sources and engines
    pub async fn start(
        &self,
        source_a: Arc<dyn AudioSource>,
        source_b: Arc<dyn AudioSource>,
        transcriber_a: Arc<dyn Transcriber>,
        transcriber_b: Arc<dyn Transcriber>,
        translator: Arc<dyn Translator>,
    ) -> Result<()> {
        // Atomic check-and-set to prevent TOCTOU race
        {
            let mut running = self.running.write().await;
            if *running {
                return Err(Error::AlreadyRunning);
            }
            *running = true;
        }

        info!(
            "Starting conversation mode: {} <-> {}",
            self.config.language_a.as_code(),
            self.config.language_b.as_code()
        );
        self.event_tx.send(ConversationEvent::Started).await.ok();

        // Spawn Speaker A pipeline: speaks language_a, translates to language_b
        let running_a = self.running.clone();
        let tx_a = self.event_tx.clone();
        let lang_a = self.config.language_a.clone();
        let lang_b = self.config.language_b.clone();
        let translator_a = translator.clone();
        let config_a = self.config.streaming_config.clone();

        tokio::task::spawn_local(async move {
            Self::run_speaker_pipeline(
                Speaker::A,
                running_a,
                source_a,
                transcriber_a,
                translator_a,
                lang_a,
                lang_b,
                tx_a,
                config_a,
            )
            .await;
        });

        // Spawn Speaker B pipeline: speaks language_b, translates to language_a
        let running_b = self.running.clone();
        let tx_b = self.event_tx.clone();
        let lang_a2 = self.config.language_a.clone();
        let lang_b2 = self.config.language_b.clone();
        let config_b = self.config.streaming_config.clone();

        tokio::task::spawn_local(async move {
            Self::run_speaker_pipeline(
                Speaker::B,
                running_b,
                source_b,
                transcriber_b,
                translator,
                lang_b2, // Speaker B speaks language_b
                lang_a2, // Translate to language_a
                tx_b,
                config_b,
            )
            .await;
        });

        Ok(())
    }

    /// Stop the conversation
    pub async fn stop(&self) -> Result<()> {
        let mut running = self.running.write().await;
        *running = false;
        info!("Stopping conversation mode");
        self.event_tx.send(ConversationEvent::Stopped).await.ok();
        Ok(())
    }

    /// Check if conversation is running
    pub async fn is_running(&self) -> bool {
        *self.running.read().await
    }

    /// Get event receiver
    pub async fn events(&self) -> tokio::sync::MutexGuard<'_, mpsc::Receiver<ConversationEvent>> {
        self.event_rx.lock().await
    }

    /// Run a single speaker's pipeline
    #[allow(clippy::too_many_arguments)]
    async fn run_speaker_pipeline(
        speaker: Speaker,
        running: Arc<RwLock<bool>>,
        audio_source: Arc<dyn AudioSource>,
        transcriber: Arc<dyn Transcriber>,
        translator: Arc<dyn Translator>,
        source_lang: Language,
        target_lang: Language,
        event_tx: mpsc::Sender<ConversationEvent>,
        streaming_config: StreamingConfig,
    ) {
        let mut streamer = StreamingTranscriber::without_vad(streaming_config, transcriber);

        while *running.read().await {
            // Capture audio
            match tokio::time::timeout(std::time::Duration::from_secs(1), audio_source.capture())
                .await
            {
                Ok(Ok(chunk)) => {
                    // Process through streaming transcriber
                    match streamer.process_chunk(&chunk).await {
                        Ok(events) => {
                            for event in events {
                                match event {
                                    StreamingEvent::PartialTranscription(t) => {
                                        event_tx
                                            .send(ConversationEvent::PartialTranscription {
                                                speaker,
                                                text: t.text,
                                            })
                                            .await
                                            .ok();
                                    }
                                    StreamingEvent::FinalTranscription(t) => {
                                        if t.text.trim().is_empty() {
                                            continue;
                                        }

                                        // Translate
                                        match translator
                                            .translate(&t.text, &source_lang, &target_lang)
                                            .await
                                        {
                                            Ok(translation) => {
                                                event_tx
                                                    .send(ConversationEvent::Translation {
                                                        speaker,
                                                        original_text: t.text,
                                                        translated_text: translation.text,
                                                        confidence: translation.confidence,
                                                    })
                                                    .await
                                                    .ok();
                                            }
                                            Err(e) => {
                                                error!("{} translation error: {}", speaker, e);
                                                event_tx
                                                    .send(ConversationEvent::Error {
                                                        speaker,
                                                        message: format!("Translation: {}", e),
                                                    })
                                                    .await
                                                    .ok();
                                            }
                                        }
                                    }
                                    StreamingEvent::SpeechStarted { .. } => {
                                        event_tx
                                            .send(ConversationEvent::SpeakerActivity {
                                                speaker,
                                                is_speaking: true,
                                            })
                                            .await
                                            .ok();
                                    }
                                    StreamingEvent::SpeechEnded { .. } => {
                                        event_tx
                                            .send(ConversationEvent::SpeakerActivity {
                                                speaker,
                                                is_speaking: false,
                                            })
                                            .await
                                            .ok();
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            error!("{} streaming error: {}", speaker, e);
                            event_tx
                                .send(ConversationEvent::Error {
                                    speaker,
                                    message: e.to_string(),
                                })
                                .await
                                .ok();
                        }
                    }
                }
                Ok(Err(e)) => {
                    error!("{} audio capture error: {}", speaker, e);
                    event_tx
                        .send(ConversationEvent::Error {
                            speaker,
                            message: format!("Audio: {}", e),
                        })
                        .await
                        .ok();
                }
                Err(_) => {
                    // Timeout — continue
                }
            }
        }

        debug!("{} pipeline loop ended", speaker);
    }
}

/// Builder for ConversationPipeline
pub struct ConversationPipelineBuilder {
    config: ConversationConfig,
}

impl ConversationPipelineBuilder {
    pub fn new() -> Self {
        Self {
            config: ConversationConfig::default(),
        }
    }

    pub fn language_a(mut self, lang: Language) -> Self {
        self.config.language_a = lang;
        self
    }

    pub fn language_b(mut self, lang: Language) -> Self {
        self.config.language_b = lang;
        self
    }

    pub fn source_a_device(mut self, device_id: String) -> Self {
        self.config.source_a_device = Some(device_id);
        self
    }

    pub fn source_b_device(mut self, device_id: String) -> Self {
        self.config.source_b_device = Some(device_id);
        self
    }

    pub fn streaming_config(mut self, config: StreamingConfig) -> Self {
        self.config.streaming_config = config;
        self
    }

    pub fn build(self) -> ConversationPipeline {
        ConversationPipeline::new(self.config)
    }
}

impl Default for ConversationPipelineBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_speaker_display() {
        assert_eq!(format!("{}", Speaker::A), "Speaker A");
        assert_eq!(format!("{}", Speaker::B), "Speaker B");
    }

    #[test]
    fn test_conversation_config_default() {
        let config = ConversationConfig::default();
        assert_eq!(config.language_a, Language::En);
        assert_eq!(config.language_b, Language::Es);
        assert!(config.source_a_device.is_none());
    }

    #[test]
    fn test_conversation_builder() {
        let pipeline = ConversationPipelineBuilder::new()
            .language_a(Language::Fr)
            .language_b(Language::De)
            .build();
        assert_eq!(pipeline.config.language_a, Language::Fr);
        assert_eq!(pipeline.config.language_b, Language::De);
    }

    #[test]
    fn test_conversation_event_variants() {
        let _translation = ConversationEvent::Translation {
            speaker: Speaker::A,
            original_text: "hello".to_string(),
            translated_text: "hola".to_string(),
            confidence: 0.95,
        };
        let _partial = ConversationEvent::PartialTranscription {
            speaker: Speaker::B,
            text: "partial...".to_string(),
        };
        let _activity = ConversationEvent::SpeakerActivity {
            speaker: Speaker::A,
            is_speaking: true,
        };
        let _error = ConversationEvent::Error {
            speaker: Speaker::B,
            message: "test error".to_string(),
        };
        let _started = ConversationEvent::Started;
        let _stopped = ConversationEvent::Stopped;
    }
}
