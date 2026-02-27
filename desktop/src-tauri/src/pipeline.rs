//! Pipeline manager for the desktop app

use bbb_audio::{AudioSource, MicrophoneSource};
use bbb_config::{ApiKeyStore, ApiKeyType};
use bbb_core::conversation::{ConversationConfig, ConversationEvent, ConversationPipeline};
use bbb_core::{
    BufferMode, Language, OutputMode, Pipeline, PipelineBuilder, PipelineConfig, Translation,
};
use bbb_transcribe::{StubTranscriber, WhisperTranscriber};
use bbb_translate::{DeepLTranslator, NllbTranslator, OpenAiTranslator, StubTranslator};
use std::collections::VecDeque;
use std::sync::Arc;
use tauri::{AppHandle, Manager};
use tokio::sync::Mutex;
use tracing::{info, warn};

/// Manages the translation pipeline lifecycle
pub struct PipelineManager {
    pipeline: Option<Arc<Pipeline>>,
    conversation: Option<Arc<ConversationPipeline>>,
    translations: Arc<Mutex<VecDeque<Translation>>>,
    detected_language: Option<Language>,
    #[allow(dead_code)]
    config: PipelineConfig,
    app_handle: Option<AppHandle>,
}

impl PipelineManager {
    /// Create a new pipeline manager
    pub fn new() -> Self {
        Self {
            pipeline: None,
            conversation: None,
            translations: Arc::new(Mutex::new(VecDeque::with_capacity(100))),
            detected_language: None,
            config: PipelineConfig::default(),
            app_handle: None,
        }
    }

    /// Set the app handle for emitting events to the frontend
    pub fn set_app_handle(&mut self, handle: AppHandle) {
        self.app_handle = Some(handle);
    }

    /// Start the pipeline
    pub async fn start(
        &mut self,
        source_lang: Language,
        target_lang: Language,
        can_use_cloud: bool,
    ) -> anyhow::Result<()> {
        // Stop existing pipeline if running
        if self.pipeline.is_some() {
            self.stop().await?;
        }

        // Build configuration
        let _config = PipelineConfig {
            source_language: source_lang.clone(),
            target_language: target_lang.clone(),
            output_mode: OutputMode::Subtitles,
            buffer_mode: BufferMode::Balanced,
            buffer_strategy: bbb_core::pipeline::BufferStrategy::default(),
            use_local: true,
            use_cloud: can_use_cloud,
            subscription_tier: if can_use_cloud {
                bbb_core::SubscriptionTier::Pro
            } else {
                bbb_core::SubscriptionTier::Free
            },
            max_concurrent: 3,
            tts_voice: None,
        };

        // Create audio source
        let audio_source: Arc<dyn AudioSource> = Arc::new(MicrophoneSource::new());

        // Select transcriber based on config / available API keys
        let transcriber: Arc<dyn bbb_transcribe::Transcriber> = if can_use_cloud {
            if let Ok(Some(key)) = ApiKeyStore::get(&ApiKeyType::OpenAI) {
                info!("Using OpenAI cloud transcriber");
                let mut t = bbb_transcribe::OpenAiTranscriber::new(key);
                if source_lang != Language::Auto {
                    t = t.with_language(source_lang.clone());
                }
                Arc::new(t)
            } else {
                Self::make_local_transcriber(source_lang.clone())
            }
        } else {
            Self::make_local_transcriber(source_lang.clone())
        };

        // Select translator based on config / available API keys
        let translator: Arc<dyn bbb_translate::Translator> = if can_use_cloud {
            if let Ok(Some(key)) = ApiKeyStore::get(&ApiKeyType::DeepL) {
                info!("Using DeepL cloud translator");
                Arc::new(DeepLTranslator::new(key))
            } else if let Ok(Some(key)) = ApiKeyStore::get(&ApiKeyType::OpenAI) {
                info!("Using OpenAI cloud translator");
                Arc::new(OpenAiTranslator::new(key))
            } else {
                Self::make_local_translator()
            }
        } else {
            Self::make_local_translator()
        };

        // Build and start pipeline
        let pipeline = PipelineBuilder::new()
            .source_language(source_lang)
            .target_language(target_lang)
            .output_mode(OutputMode::Subtitles)
            .buffer_mode(BufferMode::Balanced)
            .use_local(true)
            .use_cloud(can_use_cloud)
            .audio_source(audio_source)
            .transcriber(transcriber)
            .translator(translator)
            .build()?;

        let pipeline = Arc::new(pipeline);
        self.pipeline = Some(pipeline.clone());

        // Start the pipeline
        pipeline.start().await?;

        // Spawn task to collect translations and emit events to frontend
        let translations = self.translations.clone();
        let app_handle = self.app_handle.clone();
        tokio::spawn(async move {
            let mut events = pipeline.events().await;
            while let Some(event) = events.recv().await {
                match event {
                    bbb_core::pipeline::PipelineEvent::Translation(t) => {
                        if let Some(ref handle) = app_handle {
                            let _ = handle.emit_all("translation", &t);
                        }
                        let mut trans = translations.lock().await;
                        trans.push_front(t);
                        if trans.len() > 100 {
                            trans.pop_back();
                        }
                    }
                    bbb_core::pipeline::PipelineEvent::LanguageDetected(lang) => {
                        if let Some(ref handle) = app_handle {
                            let _ = handle.emit_all("language-detected", lang.as_code());
                        }
                    }
                    bbb_core::pipeline::PipelineEvent::Error(msg) => {
                        if let Some(ref handle) = app_handle {
                            let _ = handle.emit_all("pipeline-error", &msg);
                        }
                    }
                    _ => {}
                }
            }
        });

        Ok(())
    }

    /// Stop the pipeline
    pub async fn stop(&mut self) -> anyhow::Result<()> {
        if let Some(pipeline) = &self.pipeline {
            pipeline.stop().await?;
            self.pipeline = None;
        }
        Ok(())
    }

    /// Check if pipeline is running
    pub fn is_running(&self) -> bool {
        self.pipeline.is_some()
    }

    /// Get detected language
    pub fn detected_language(&self) -> Option<Language> {
        self.detected_language.clone()
    }

    /// Get recent translations
    pub async fn get_translations(&self, limit: usize) -> Vec<Translation> {
        let trans = self.translations.lock().await;
        trans.iter().take(limit).cloned().collect()
    }

    /// Clear translations
    pub async fn clear_translations(&mut self) {
        let mut trans = self.translations.lock().await;
        trans.clear();
    }

    /// Create a local Whisper transcriber, falling back to stub
    fn make_local_transcriber(lang: Language) -> Arc<dyn bbb_transcribe::Transcriber> {
        let transcriber = WhisperTranscriber::with_defaults();
        if transcriber.model_exists() {
            info!("Using local Whisper transcriber");
            let t = if lang != Language::Auto {
                transcriber.with_language(lang)
            } else {
                transcriber
            };
            Arc::new(t)
        } else {
            warn!("Whisper model not found, using stub transcriber. Download a model to enable real transcription.");
            Arc::new(StubTranscriber::new(
                "[No Whisper model — download one in Settings]".to_string(),
                Language::En,
            ))
        }
    }

    /// Create a local NLLB translator, falling back to stub
    fn make_local_translator() -> Arc<dyn bbb_translate::Translator> {
        let translator = NllbTranslator::with_defaults();
        if translator.model_exists() {
            info!("Using local NLLB translator");
            Arc::new(translator)
        } else {
            warn!("NLLB model not found, using stub translator. Download a model to enable real translation.");
            Arc::new(StubTranslator::new(
                "Stub (no model)",
                "[No NLLB model — download one in Settings]",
            ))
        }
    }

    // ── Conversation Mode ──────────────────────────────

    /// Start conversation mode
    pub async fn start_conversation(
        &mut self,
        lang_a: Language,
        lang_b: Language,
        can_use_cloud: bool,
    ) -> anyhow::Result<()> {
        // Stop any existing pipeline/conversation
        if self.pipeline.is_some() {
            self.stop().await?;
        }
        if self.conversation.is_some() {
            self.stop_conversation().await?;
        }

        let config = ConversationConfig {
            language_a: lang_a.clone(),
            language_b: lang_b.clone(),
            ..ConversationConfig::default()
        };

        let conv = Arc::new(ConversationPipeline::new(config));

        // Create audio sources for both speakers
        let source_a: Arc<dyn AudioSource> = Arc::new(MicrophoneSource::new());
        let source_b: Arc<dyn AudioSource> = Arc::new(MicrophoneSource::new());

        // Create transcribers for both speakers
        let transcriber_a: Arc<dyn bbb_transcribe::Transcriber> =
            Self::make_local_transcriber(lang_a);
        let transcriber_b: Arc<dyn bbb_transcribe::Transcriber> =
            Self::make_local_transcriber(lang_b);

        // Create translator (shared)
        let translator: Arc<dyn bbb_translate::Translator> = if can_use_cloud {
            if let Ok(Some(key)) = ApiKeyStore::get(&ApiKeyType::DeepL) {
                Arc::new(DeepLTranslator::new(key))
            } else {
                Self::make_local_translator()
            }
        } else {
            Self::make_local_translator()
        };

        conv.start(source_a, source_b, transcriber_a, transcriber_b, translator)
            .await?;

        // Forward conversation events to frontend
        let app_handle = self.app_handle.clone();
        let _translations = self.translations.clone();
        let conv_ref = conv.clone();
        tokio::spawn(async move {
            let mut events = conv_ref.events().await;
            while let Some(event) = events.recv().await {
                match &event {
                    ConversationEvent::Translation {
                        speaker,
                        original_text,
                        translated_text,
                        confidence,
                    } => {
                        if let Some(ref handle) = app_handle {
                            let _ = handle.emit_all(
                                "conversation-translation",
                                serde_json::json!({
                                    "speaker": format!("{:?}", speaker),
                                    "original_text": original_text,
                                    "translated_text": translated_text,
                                    "confidence": confidence,
                                }),
                            );
                        }
                    }
                    ConversationEvent::PartialTranscription { speaker, text } => {
                        if let Some(ref handle) = app_handle {
                            let _ = handle.emit_all(
                                "conversation-partial",
                                serde_json::json!({
                                    "speaker": format!("{:?}", speaker),
                                    "text": text,
                                }),
                            );
                        }
                    }
                    ConversationEvent::SpeakerActivity {
                        speaker,
                        is_speaking,
                    } => {
                        if let Some(ref handle) = app_handle {
                            let _ = handle.emit_all(
                                "conversation-activity",
                                serde_json::json!({
                                    "speaker": format!("{:?}", speaker),
                                    "is_speaking": is_speaking,
                                }),
                            );
                        }
                    }
                    ConversationEvent::Error { speaker, message } => {
                        if let Some(ref handle) = app_handle {
                            let _ = handle.emit_all(
                                "conversation-error",
                                serde_json::json!({
                                    "speaker": format!("{:?}", speaker),
                                    "message": message,
                                }),
                            );
                        }
                    }
                    _ => {}
                }
            }
        });

        self.conversation = Some(conv);
        Ok(())
    }

    /// Stop conversation mode
    pub async fn stop_conversation(&mut self) -> anyhow::Result<()> {
        if let Some(conv) = &self.conversation {
            conv.stop().await?;
            self.conversation = None;
        }
        Ok(())
    }
}

impl Default for PipelineManager {
    fn default() -> Self {
        Self::new()
    }
}
