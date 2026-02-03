//! Pipeline manager for the desktop app

use bbb_audio::{AudioSource, MicrophoneSource, SystemAudioSource};
use bbb_config::AppConfig;
use bbb_core::{
    BufferMode, Language, OutputMode, Pipeline, PipelineBuilder, PipelineConfig, Translation,
};
use bbb_transcribe::{StubTranscriber, WhisperTranscriber};
use bbb_translate::{StubTranslator, DeepLTranslator, NllbTranslator, OpenAiTranslator};
use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Manages the translation pipeline lifecycle
pub struct PipelineManager {
    pipeline: Option<Arc<Pipeline>>,
    translations: Arc<Mutex<VecDeque<Translation>>>,
    detected_language: Option<Language>,
    config: PipelineConfig,
}

impl PipelineManager {
    /// Create a new pipeline manager
    pub fn new() -> Self {
        Self {
            pipeline: None,
            translations: Arc::new(Mutex::new(VecDeque::with_capacity(100))),
            detected_language: None,
            config: PipelineConfig::default(),
        }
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
        let config = PipelineConfig {
            source_language: source_lang,
            target_language: target_lang,
            output_mode: OutputMode::Subtitles,
            buffer_mode: BufferMode::Balanced,
            use_local: true,
            use_cloud: can_use_cloud,
            subscription_tier: if can_use_cloud {
                bbb_core::SubscriptionTier::Pro
            } else {
                bbb_core::SubscriptionTier::Free
            },
            max_concurrent: 3,
        };

        // Create audio source
        let audio_source: Arc<dyn AudioSource> = Arc::new(SystemAudioSource::new());

        // Create transcriber (local for now)
        let transcriber: Arc<dyn bbb_transcribe::Transcriber> =
            Arc::new(StubTranscriber::new(
                "Hello, this is a test transcription".to_string(),
                Language::En,
            ));

        // Create translator (local for now)
        let translator: Arc<dyn bbb_translate::Translator> =
            Arc::new(StubTranslator::new("Stub Translator", "[Translated]"));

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

        // Spawn task to collect translations
        let translations = self.translations.clone();
        tokio::spawn(async move {
            let mut events = pipeline.events().await;
            while let Some(event) = events.recv().await {
                match event {
                    bbb_core::pipeline::PipelineEvent::Translation(t) => {
                        let mut trans = translations.lock().await;
                        trans.push_front(t);
                        if trans.len() > 100 {
                            trans.pop_back();
                        }
                    }
                    bbb_core::pipeline::PipelineEvent::LanguageDetected(lang) => {
                        // Could emit this to frontend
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
    pub fn get_translations(&self, limit: usize) -> Vec<Translation> {
        // This is a synchronous method, so we can't lock the mutex here
        // In production, use a channel or shared state
        Vec::new()
    }

    /// Clear translations
    pub fn clear_translations(&mut self) {
        // Clear the translations
    }
}

impl Default for PipelineManager {
    fn default() -> Self {
        Self::new()
    }
}
