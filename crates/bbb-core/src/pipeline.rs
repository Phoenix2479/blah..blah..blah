//! Main translation pipeline

use crate::error::{Error, Result};
use crate::plugin::{Plugin, PluginManager};
use crate::types::{BufferMode, Language, OutputMode, SubscriptionTier, Translation};
use bbb_audio::{AudioChunk, AudioSource};
use bbb_transcribe::{Transcriber, Transcription};
use bbb_translate::Translator;
use bbb_tts::{SynthesizedAudio, TextToSpeech, TtsVoice};
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex, RwLock};
use tokio::time::{timeout, Duration};
use tracing::{debug, error, info};

/// Configuration for the translation pipeline
#[derive(Debug, Clone)]
pub struct PipelineConfig {
    /// Source language (Auto for detection)
    pub source_language: Language,
    /// Target language for translation
    pub target_language: Language,
    /// Output mode (subtitles, voice, or both)
    pub output_mode: OutputMode,
    /// Buffer mode for latency/accuracy tradeoff
    pub buffer_mode: BufferMode,
    /// Buffer strategy (Fixed or VadDriven)
    pub buffer_strategy: BufferStrategy,
    /// Whether to use local models
    pub use_local: bool,
    /// Whether to use cloud APIs (requires subscription)
    pub use_cloud: bool,
    /// Subscription tier
    pub subscription_tier: SubscriptionTier,
    /// Maximum concurrent translations
    pub max_concurrent: usize,
    /// Voice to use for TTS (required when output_mode is Voice or Both)
    pub tts_voice: Option<TtsVoice>,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self {
            source_language: Language::Auto,
            target_language: Language::En,
            output_mode: OutputMode::Subtitles,
            buffer_mode: BufferMode::Balanced,
            buffer_strategy: BufferStrategy::default(),
            use_local: true,
            use_cloud: false,
            subscription_tier: SubscriptionTier::Free,
            max_concurrent: 3,
            tts_voice: None,
        }
    }
}

/// Strategy for audio buffering
#[derive(Debug, Clone)]
pub enum BufferStrategy {
    /// Fixed-duration buffering based on BufferMode
    Fixed(BufferMode),
    /// VAD-driven speech segmentation
    VadDriven(crate::StreamingConfig),
}

impl Default for BufferStrategy {
    fn default() -> Self {
        BufferStrategy::Fixed(BufferMode::Balanced)
    }
}

/// Events emitted by the pipeline
#[derive(Debug, Clone, serde::Serialize)]
pub enum PipelineEvent {
    /// Pipeline started
    Started,
    /// Pipeline stopped
    Stopped,
    /// Translation completed
    Translation(Translation),
    /// Transcription received (before translation)
    Transcription(Transcription),
    /// Partial transcription (speech still ongoing, VAD mode)
    PartialTranscription(Transcription),
    /// Audio output from TTS
    AudioOutput(SynthesizedAudio),
    /// Error occurred
    Error(String),
    /// Language detected
    LanguageDetected(Language),
    /// Speech activity started (VAD mode)
    SpeechStarted { timestamp_ms: u64 },
    /// Speech activity ended (VAD mode)
    SpeechEnded { timestamp_ms: u64 },
}

/// The main translation pipeline
pub struct Pipeline {
    config: PipelineConfig,
    audio_source: Arc<dyn AudioSource>,
    transcriber: Arc<dyn Transcriber>,
    translator: Arc<dyn Translator>,
    tts: Option<Arc<dyn TextToSpeech>>,
    plugin_manager: Arc<PluginManager>,
    running: Arc<RwLock<bool>>,
    event_tx: mpsc::Sender<PipelineEvent>,
    event_rx: Arc<Mutex<mpsc::Receiver<PipelineEvent>>>,
}

impl Pipeline {
    /// Create a new pipeline builder
    pub fn builder() -> PipelineBuilder {
        PipelineBuilder::new()
    }

    /// Create a new pipeline with the given components
    pub fn new(
        config: PipelineConfig,
        audio_source: Arc<dyn AudioSource>,
        transcriber: Arc<dyn Transcriber>,
        translator: Arc<dyn Translator>,
        tts: Option<Arc<dyn TextToSpeech>>,
        plugin_manager: PluginManager,
    ) -> Self {
        let (event_tx, event_rx) = mpsc::channel(100);
        Self {
            config,
            audio_source,
            transcriber,
            translator,
            tts,
            plugin_manager: Arc::new(plugin_manager),
            running: Arc::new(RwLock::new(false)),
            event_tx,
            event_rx: Arc::new(Mutex::new(event_rx)),
        }
    }

    /// Start the pipeline
    pub async fn start(&self) -> Result<()> {
        // Check if already running
        {
            let running = self.running.read().await;
            if *running {
                return Err(Error::AlreadyRunning);
            }
        }

        // Check subscription for cloud features
        if self.config.use_cloud
            && !self
                .config
                .subscription_tier
                .has_feature(crate::types::Feature::CloudApis)
        {
            return Err(Error::SubscriptionRequired("Cloud APIs".to_string()));
        }

        // Mark as running
        {
            let mut running = self.running.write().await;
            *running = true;
        }

        info!("Starting translation pipeline");
        self.plugin_manager.dispatch_start();
        self.event_tx.send(PipelineEvent::Started).await.ok();

        // Spawn the main pipeline task
        let running = self.running.clone();
        let audio_source = self.audio_source.clone();
        let transcriber = self.transcriber.clone();
        let translator = self.translator.clone();
        let tts = self.tts.clone();
        let plugin_manager = self.plugin_manager.clone();
        let event_tx = self.event_tx.clone();
        let config = self.config.clone();
        let tts_voice = self.config.tts_voice.clone();

        // Use spawn_local since AudioSource is not Send (cpal::Stream is not thread-safe)
        // This requires the caller to run within a LocalSet
        tokio::task::spawn_local(async move {
            Self::run_pipeline(
                running,
                audio_source,
                transcriber,
                translator,
                tts,
                tts_voice,
                plugin_manager,
                event_tx,
                config,
            )
            .await;
        });

        Ok(())
    }

    /// Stop the pipeline
    pub async fn stop(&self) -> Result<()> {
        let mut running = self.running.write().await;
        *running = false;
        info!("Stopping translation pipeline");
        self.plugin_manager.dispatch_stop();
        self.event_tx.send(PipelineEvent::Stopped).await.ok();
        Ok(())
    }

    /// Check if pipeline is running
    pub async fn is_running(&self) -> bool {
        *self.running.read().await
    }

    /// Get event receiver
    pub async fn events(&self) -> tokio::sync::MutexGuard<'_, mpsc::Receiver<PipelineEvent>> {
        self.event_rx.lock().await
    }

    /// Main pipeline loop
    #[allow(clippy::too_many_arguments)]
    async fn run_pipeline(
        running: Arc<RwLock<bool>>,
        audio_source: Arc<dyn AudioSource>,
        transcriber: Arc<dyn Transcriber>,
        translator: Arc<dyn Translator>,
        tts: Option<Arc<dyn TextToSpeech>>,
        tts_voice: Option<TtsVoice>,
        plugin_manager: Arc<PluginManager>,
        event_tx: mpsc::Sender<PipelineEvent>,
        config: PipelineConfig,
    ) {
        let buffer_duration = Duration::from_millis(config.buffer_mode.duration_ms());
        let mut audio_buffer: Vec<AudioChunk> = Vec::new();

        while *running.read().await {
            // Capture audio chunk
            match timeout(Duration::from_secs(1), audio_source.capture()).await {
                Ok(Ok(chunk)) => {
                    debug!("Captured audio chunk: {} samples", chunk.samples.len());
                    // Run audio through plugin filters
                    let chunk = plugin_manager.dispatch_audio(&chunk);
                    audio_buffer.push(chunk);
                }
                Ok(Err(e)) => {
                    error!("Audio capture error: {}", e);
                    event_tx
                        .send(PipelineEvent::Error(format!("Audio: {}", e)))
                        .await
                        .ok();
                    continue;
                }
                Err(_) => {
                    // Timeout - check if we should flush buffer
                }
            }

            // Check if we have enough audio buffered
            let total_duration: Duration = audio_buffer
                .iter()
                .map(|c| Duration::from_millis(c.duration_ms))
                .sum();

            if total_duration >= buffer_duration {
                // Process buffered audio
                let audio_to_process = std::mem::take(&mut audio_buffer);
                let combined = combine_audio_chunks(audio_to_process);

                // Transcribe
                let transcription = match transcriber.transcribe(&combined).await {
                    Ok(t) => t,
                    Err(e) => {
                        error!("Transcription error: {}", e);
                        event_tx
                            .send(PipelineEvent::Error(format!("Transcription: {}", e)))
                            .await
                            .ok();
                        continue;
                    }
                };

                // Skip if no speech detected
                if transcription.text.trim().is_empty() {
                    continue;
                }

                // Run transcription through plugin filters
                let filtered_text = plugin_manager.dispatch_transcription(&transcription);
                let transcription = if filtered_text != transcription.text {
                    Transcription {
                        text: filtered_text,
                        ..transcription
                    }
                } else {
                    transcription
                };

                event_tx
                    .send(PipelineEvent::Transcription(transcription.clone()))
                    .await
                    .ok();

                // Determine source language
                let source_lang = if config.source_language == Language::Auto {
                    transcription.language.clone()
                } else {
                    config.source_language.clone()
                };

                // Send language detection event if auto
                if config.source_language == Language::Auto {
                    event_tx
                        .send(PipelineEvent::LanguageDetected(source_lang.clone()))
                        .await
                        .ok();
                }

                // Translate
                let start_time = std::time::Instant::now();
                match translator
                    .translate(&transcription.text, &source_lang, &config.target_language)
                    .await
                {
                    Ok(translation) => {
                        let processing_time = start_time.elapsed().as_millis() as u64;

                        // Run translation through plugin hooks
                        let filtered_translation_text =
                            plugin_manager.dispatch_translation(&translation);

                        let result = Translation {
                            id: uuid::Uuid::new_v4(),
                            timestamp: chrono::Utc::now(),
                            source_language: source_lang,
                            target_language: config.target_language.clone(),
                            original_text: transcription.text,
                            translated_text: filtered_translation_text,
                            confidence: translation.confidence,
                            audio_duration_ms: combined.duration_ms,
                            processing_time_ms: processing_time,
                        };

                        debug!("Translation completed: {:?}", result);
                        let translated_text = result.translated_text.clone();

                        // Dispatch translation event to plugins
                        plugin_manager.dispatch_event(&PipelineEvent::Translation(result.clone()));

                        event_tx.send(PipelineEvent::Translation(result)).await.ok();

                        // Invoke TTS if output mode includes voice
                        if matches!(config.output_mode, OutputMode::Voice | OutputMode::Both) {
                            if let (Some(tts_engine), Some(voice)) = (&tts, &tts_voice) {
                                match tts_engine.synthesize(&translated_text, voice).await {
                                    Ok(audio) => {
                                        debug!("TTS synthesis completed: {}ms", audio.duration_ms);
                                        event_tx.send(PipelineEvent::AudioOutput(audio)).await.ok();
                                    }
                                    Err(e) => {
                                        error!("TTS error: {}", e);
                                        event_tx
                                            .send(PipelineEvent::Error(format!("TTS: {}", e)))
                                            .await
                                            .ok();
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        error!("Translation error: {}", e);
                        event_tx
                            .send(PipelineEvent::Error(format!("Translation: {}", e)))
                            .await
                            .ok();
                    }
                }
            }
        }

        info!("Pipeline loop ended");
    }
}

/// Builder for creating pipelines
pub struct PipelineBuilder {
    config: PipelineConfig,
    audio_source: Option<Arc<dyn AudioSource>>,
    transcriber: Option<Arc<dyn Transcriber>>,
    translator: Option<Arc<dyn Translator>>,
    tts: Option<Arc<dyn TextToSpeech>>,
    plugins: Vec<Arc<dyn Plugin>>,
}

impl PipelineBuilder {
    /// Create a new builder with default config
    pub fn new() -> Self {
        Self {
            config: PipelineConfig::default(),
            audio_source: None,
            transcriber: None,
            translator: None,
            tts: None,
            plugins: Vec::new(),
        }
    }

    /// Set source language
    pub fn source_language(mut self, lang: Language) -> Self {
        self.config.source_language = lang;
        self
    }

    /// Set target language
    pub fn target_language(mut self, lang: Language) -> Self {
        self.config.target_language = lang;
        self
    }

    /// Set output mode
    pub fn output_mode(mut self, mode: OutputMode) -> Self {
        self.config.output_mode = mode;
        self
    }

    /// Set buffer mode
    pub fn buffer_mode(mut self, mode: BufferMode) -> Self {
        self.config.buffer_mode = mode;
        self
    }

    /// Set buffer strategy
    pub fn buffer_strategy(mut self, strategy: BufferStrategy) -> Self {
        self.config.buffer_strategy = strategy;
        self
    }

    /// Set whether to use local models
    pub fn use_local(mut self, use_local: bool) -> Self {
        self.config.use_local = use_local;
        self
    }

    /// Set whether to use cloud APIs
    pub fn use_cloud(mut self, use_cloud: bool) -> Self {
        self.config.use_cloud = use_cloud;
        self
    }

    /// Set subscription tier
    pub fn subscription_tier(mut self, tier: SubscriptionTier) -> Self {
        self.config.subscription_tier = tier;
        self
    }

    /// Set audio source
    pub fn audio_source(mut self, source: Arc<dyn AudioSource>) -> Self {
        self.audio_source = Some(source);
        self
    }

    /// Set transcriber
    pub fn transcriber(mut self, transcriber: Arc<dyn Transcriber>) -> Self {
        self.transcriber = Some(transcriber);
        self
    }

    /// Set translator
    pub fn translator(mut self, translator: Arc<dyn Translator>) -> Self {
        self.translator = Some(translator);
        self
    }

    /// Set TTS
    pub fn tts(mut self, tts: Arc<dyn TextToSpeech>) -> Self {
        self.tts = Some(tts);
        self
    }

    /// Set TTS voice
    pub fn tts_voice(mut self, voice: TtsVoice) -> Self {
        self.config.tts_voice = Some(voice);
        self
    }

    /// Add a single plugin
    pub fn plugin(mut self, plugin: Arc<dyn Plugin>) -> Self {
        self.plugins.push(plugin);
        self
    }

    /// Add multiple plugins
    pub fn plugins(mut self, plugins: Vec<Arc<dyn Plugin>>) -> Self {
        self.plugins.extend(plugins);
        self
    }

    /// Build the pipeline
    pub fn build(self) -> Result<Pipeline> {
        let audio_source = self
            .audio_source
            .ok_or_else(|| Error::Config("Audio source required".to_string()))?;
        let transcriber = self
            .transcriber
            .ok_or_else(|| Error::Config("Transcriber required".to_string()))?;
        let translator = self
            .translator
            .ok_or_else(|| Error::Config("Translator required".to_string()))?;

        let mut plugin_manager = PluginManager::new();
        for p in self.plugins {
            plugin_manager.register(p);
        }

        Ok(Pipeline::new(
            self.config,
            audio_source,
            transcriber,
            translator,
            self.tts,
            plugin_manager,
        ))
    }
}

impl Default for PipelineBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Combine multiple audio chunks into one
fn combine_audio_chunks(chunks: Vec<AudioChunk>) -> AudioChunk {
    let mut all_samples = Vec::new();
    let mut total_duration_ms = 0;
    let sample_rate = chunks.first().map(|c| c.sample_rate).unwrap_or(16000);

    for chunk in chunks {
        all_samples.extend_from_slice(&chunk.samples);
        total_duration_ms += chunk.duration_ms;
    }

    AudioChunk {
        samples: all_samples,
        sample_rate,
        channels: 1,
        duration_ms: total_duration_ms,
        timestamp: chrono::Utc::now(),
    }
}

#[cfg(test)]
#[allow(clippy::arc_with_non_send_sync)]
mod tests {
    use super::*;
    use bbb_audio::AudioChunk;

    #[test]
    fn test_pipeline_config_default() {
        let config = PipelineConfig::default();
        assert_eq!(config.source_language, Language::Auto);
        assert_eq!(config.target_language, Language::En);
        assert_eq!(config.output_mode, OutputMode::Subtitles);
        assert_eq!(config.buffer_mode, BufferMode::Balanced);
        assert!(config.use_local);
        assert!(!config.use_cloud);
        assert!(config.tts_voice.is_none());
    }

    #[test]
    fn test_pipeline_builder_missing_audio_source() {
        let result = PipelineBuilder::new()
            .transcriber(Arc::new(bbb_transcribe::StubTranscriber::new(
                "test".to_string(),
                Language::En,
            )))
            .translator(Arc::new(bbb_translate::StubTranslator::new("s", "p")))
            .build();
        match result {
            Err(e) => assert!(e.to_string().contains("Audio source"), "Got: {}", e),
            Ok(_) => panic!("Expected error for missing audio source"),
        }
    }

    #[test]
    fn test_pipeline_builder_missing_transcriber() {
        let result = PipelineBuilder::new()
            .audio_source(Arc::new(bbb_audio::FileSource::new(
                std::path::PathBuf::from("test.wav"),
            )))
            .translator(Arc::new(bbb_translate::StubTranslator::new("s", "p")))
            .build();
        match result {
            Err(e) => assert!(e.to_string().contains("Transcriber"), "Got: {}", e),
            Ok(_) => panic!("Expected error for missing transcriber"),
        }
    }

    #[test]
    fn test_pipeline_builder_missing_translator() {
        let result = PipelineBuilder::new()
            .audio_source(Arc::new(bbb_audio::FileSource::new(
                std::path::PathBuf::from("test.wav"),
            )))
            .transcriber(Arc::new(bbb_transcribe::StubTranscriber::new(
                "test".to_string(),
                Language::En,
            )))
            .build();
        match result {
            Err(e) => assert!(e.to_string().contains("Translator"), "Got: {}", e),
            Ok(_) => panic!("Expected error for missing translator"),
        }
    }

    #[test]
    fn test_pipeline_builder_success() {
        let result = PipelineBuilder::new()
            .source_language(Language::En)
            .target_language(Language::Es)
            .output_mode(OutputMode::Both)
            .audio_source(Arc::new(bbb_audio::FileSource::new(
                std::path::PathBuf::from("test.wav"),
            )))
            .transcriber(Arc::new(bbb_transcribe::StubTranscriber::new(
                "test".to_string(),
                Language::En,
            )))
            .translator(Arc::new(bbb_translate::StubTranslator::new("s", "p")))
            .build();
        assert!(result.is_ok());
    }

    #[test]
    fn test_combine_audio_chunks() {
        let chunks = vec![
            AudioChunk::new(vec![0.1, 0.2], 16000, 1),
            AudioChunk::new(vec![0.3, 0.4], 16000, 1),
        ];
        let combined = combine_audio_chunks(chunks);
        assert_eq!(combined.samples, vec![0.1, 0.2, 0.3, 0.4]);
        assert_eq!(combined.sample_rate, 16000);
    }

    #[test]
    fn test_combine_audio_chunks_empty() {
        let combined = combine_audio_chunks(vec![]);
        assert!(combined.samples.is_empty());
        assert_eq!(combined.sample_rate, 16000);
    }

    #[test]
    fn test_pipeline_event_variants() {
        let _started = PipelineEvent::Started;
        let _stopped = PipelineEvent::Stopped;
        let _error = PipelineEvent::Error("test".to_string());
        let _lang = PipelineEvent::LanguageDetected(Language::Fr);
    }
}
