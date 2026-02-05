//! Main translation pipeline

use crate::error::{Error, Result};
use crate::types::{BufferMode, Language, OutputMode, SubscriptionTier, Translation};
use bbb_audio::{AudioChunk, AudioSource};
use bbb_transcribe::{Transcriber, Transcription};
use bbb_translate::Translator;
use bbb_tts::TextToSpeech;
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
    /// Whether to use local models
    pub use_local: bool,
    /// Whether to use cloud APIs (requires subscription)
    pub use_cloud: bool,
    /// Subscription tier
    pub subscription_tier: SubscriptionTier,
    /// Maximum concurrent translations
    pub max_concurrent: usize,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self {
            source_language: Language::Auto,
            target_language: Language::En,
            output_mode: OutputMode::Subtitles,
            buffer_mode: BufferMode::Balanced,
            use_local: true,
            use_cloud: false,
            subscription_tier: SubscriptionTier::Free,
            max_concurrent: 3,
        }
    }
}

/// Events emitted by the pipeline
#[derive(Debug, Clone)]
pub enum PipelineEvent {
    /// Pipeline started
    Started,
    /// Pipeline stopped
    Stopped,
    /// Translation completed
    Translation(Translation),
    /// Transcription received (before translation)
    Transcription(Transcription),
    /// Error occurred
    Error(String),
    /// Language detected
    LanguageDetected(Language),
}

/// The main translation pipeline
pub struct Pipeline {
    config: PipelineConfig,
    audio_source: Arc<dyn AudioSource>,
    transcriber: Arc<dyn Transcriber>,
    translator: Arc<dyn Translator>,
    tts: Option<Arc<dyn TextToSpeech>>,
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
    ) -> Self {
        let (event_tx, event_rx) = mpsc::channel(100);
        Self {
            config,
            audio_source,
            transcriber,
            translator,
            tts,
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
        self.event_tx.send(PipelineEvent::Started).await.ok();

        // Spawn the main pipeline task
        let running = self.running.clone();
        let audio_source = self.audio_source.clone();
        let transcriber = self.transcriber.clone();
        let translator = self.translator.clone();
        let tts = self.tts.clone();
        let event_tx = self.event_tx.clone();
        let config = self.config.clone();

        // Use spawn_local since AudioSource is not Send (cpal::Stream is not thread-safe)
        // This requires the caller to run within a LocalSet
        tokio::task::spawn_local(async move {
            Self::run_pipeline(
                running,
                audio_source,
                transcriber,
                translator,
                tts,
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
    async fn run_pipeline(
        running: Arc<RwLock<bool>>,
        audio_source: Arc<dyn AudioSource>,
        transcriber: Arc<dyn Transcriber>,
        translator: Arc<dyn Translator>,
        _tts: Option<Arc<dyn TextToSpeech>>,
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

                        let result = Translation {
                            id: uuid::Uuid::new_v4(),
                            timestamp: chrono::Utc::now(),
                            source_language: source_lang,
                            target_language: config.target_language.clone(),
                            original_text: transcription.text,
                            translated_text: translation.text,
                            confidence: translation.confidence,
                            audio_duration_ms: combined.duration_ms,
                            processing_time_ms: processing_time,
                        };

                        debug!("Translation completed: {:?}", result);
                        event_tx.send(PipelineEvent::Translation(result)).await.ok();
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

        Ok(Pipeline::new(
            self.config,
            audio_source,
            transcriber,
            translator,
            self.tts,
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
