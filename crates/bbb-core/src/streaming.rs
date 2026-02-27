//! Streaming transcription with VAD-driven speech segmentation
//!
//! Manages a sliding window of audio, feeds the VAD processor,
//! queues speech segments for transcription, and emits partial
//! transcription events when speech is ongoing.

#[cfg(feature = "vad")]
use bbb_audio::vad::{VadConfig, VadEvent, VadProcessor};
use bbb_audio::AudioChunk;
use bbb_transcribe::{Transcriber, Transcription};
use std::sync::Arc;
use tracing::{debug, error};

/// Configuration for streaming transcription
#[derive(Debug, Clone)]
pub struct StreamingConfig {
    /// Maximum window of audio to keep in seconds
    pub max_window_secs: f32,
    /// Overlap between windows in seconds
    pub overlap_secs: f32,
    /// Whether to emit partial transcriptions
    pub emit_partials: bool,
    /// Minimum segment duration in milliseconds to transcribe
    pub min_segment_ms: u64,
    /// Interval for partial transcription emission (ms of continuous speech)
    pub partial_interval_ms: u64,
    /// VAD configuration
    #[cfg(feature = "vad")]
    pub vad_config: VadConfig,
}

impl Default for StreamingConfig {
    fn default() -> Self {
        Self {
            max_window_secs: 30.0,
            overlap_secs: 0.5,
            emit_partials: true,
            min_segment_ms: 250,
            partial_interval_ms: 2000,
            #[cfg(feature = "vad")]
            vad_config: VadConfig::default(),
        }
    }
}

/// Events from the streaming transcriber
#[derive(Debug, Clone)]
pub enum StreamingEvent {
    /// Partial transcription (speech still ongoing)
    PartialTranscription(Transcription),
    /// Final transcription (speech segment complete)
    FinalTranscription(Transcription),
    /// Speech activity detected
    SpeechStarted { timestamp_ms: u64 },
    /// Speech ended
    SpeechEnded { timestamp_ms: u64 },
}

/// Streaming transcriber that uses VAD for speech segmentation
pub struct StreamingTranscriber {
    #[allow(dead_code)] // used when vad feature is enabled
    config: StreamingConfig,
    #[cfg(feature = "vad")]
    vad: Option<VadProcessor>,
    transcriber: Arc<dyn Transcriber>,
    /// Duration of continuous speech without a partial emission
    last_partial_duration_ms: u64,
}

impl StreamingTranscriber {
    /// Create a new streaming transcriber
    #[cfg(feature = "vad")]
    pub fn new(
        config: StreamingConfig,
        vad_model_path: &std::path::Path,
        transcriber: Arc<dyn Transcriber>,
    ) -> Result<Self, bbb_audio::Error> {
        let vad = VadProcessor::new(vad_model_path, config.vad_config.clone())?;
        Ok(Self {
            config,
            vad: Some(vad),
            transcriber,
            last_partial_duration_ms: 0,
        })
    }

    /// Create without VAD (fallback — processes all audio as speech)
    pub fn without_vad(config: StreamingConfig, transcriber: Arc<dyn Transcriber>) -> Self {
        Self {
            config,
            #[cfg(feature = "vad")]
            vad: None,
            transcriber,
            last_partial_duration_ms: 0,
        }
    }

    /// Process an audio chunk and return streaming events
    pub async fn process_chunk(
        &mut self,
        chunk: &AudioChunk,
    ) -> Result<Vec<StreamingEvent>, crate::Error> {
        let mut events = Vec::new();

        #[cfg(feature = "vad")]
        if let Some(ref mut vad) = self.vad {
            let vad_events = vad.process(chunk).map_err(crate::Error::Audio)?;

            for vad_event in vad_events {
                match vad_event {
                    VadEvent::SpeechStart { timestamp_ms } => {
                        self.last_partial_duration_ms = 0;
                        events.push(StreamingEvent::SpeechStarted { timestamp_ms });
                    }
                    VadEvent::SpeechEnd { segment } => {
                        // Transcribe the complete segment
                        let audio_chunk = AudioChunk::new(
                            segment.samples,
                            16000, // VAD always outputs 16kHz
                            1,
                        );

                        match self.transcriber.transcribe(&audio_chunk).await {
                            Ok(transcription) if !transcription.is_empty() => {
                                events.push(StreamingEvent::FinalTranscription(transcription));
                            }
                            Ok(_) => {
                                debug!("Empty transcription from speech segment, skipping");
                            }
                            Err(e) => {
                                error!("Transcription error for speech segment: {}", e);
                            }
                        }

                        self.last_partial_duration_ms = 0;
                        events.push(StreamingEvent::SpeechEnded {
                            timestamp_ms: segment.end_ms,
                        });
                    }
                    VadEvent::SpeechContinuing { duration_ms } => {
                        // Emit partial transcription if configured
                        if self.config.emit_partials
                            && duration_ms - self.last_partial_duration_ms
                                >= self.config.partial_interval_ms
                        {
                            if let Some(samples) = vad.current_speech_samples() {
                                let audio_chunk = AudioChunk::new(samples.to_vec(), 16000, 1);

                                match self.transcriber.transcribe(&audio_chunk).await {
                                    Ok(transcription) if !transcription.is_empty() => {
                                        events.push(StreamingEvent::PartialTranscription(
                                            transcription,
                                        ));
                                        self.last_partial_duration_ms = duration_ms;
                                    }
                                    Ok(_) => {}
                                    Err(e) => {
                                        debug!("Partial transcription error: {}", e);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            return Ok(events);
        }

        // Fallback: no VAD, just transcribe everything
        if !chunk.is_silent(0.01) {
            match self.transcriber.transcribe(chunk).await {
                Ok(transcription) if !transcription.is_empty() => {
                    events.push(StreamingEvent::FinalTranscription(transcription));
                }
                Ok(_) => {}
                Err(e) => {
                    error!("Transcription error: {}", e);
                }
            }
        }

        Ok(events)
    }

    /// Reset the streaming state
    pub fn reset(&mut self) {
        #[cfg(feature = "vad")]
        if let Some(ref mut vad) = self.vad {
            vad.reset();
        }
        self.last_partial_duration_ms = 0;
    }

    /// Whether VAD is enabled
    pub fn has_vad(&self) -> bool {
        #[cfg(feature = "vad")]
        {
            self.vad.is_some()
        }
        #[cfg(not(feature = "vad"))]
        {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bbb_transcribe::StubTranscriber;

    #[test]
    fn test_streaming_config_default() {
        let config = StreamingConfig::default();
        assert_eq!(config.max_window_secs, 30.0);
        assert!(config.emit_partials);
        assert_eq!(config.min_segment_ms, 250);
        assert_eq!(config.partial_interval_ms, 2000);
    }

    #[tokio::test]
    async fn test_streaming_without_vad_silent() {
        let transcriber = Arc::new(StubTranscriber::new(
            "test".to_string(),
            bbb_types::Language::En,
        ));
        let mut streamer =
            StreamingTranscriber::without_vad(StreamingConfig::default(), transcriber);

        // Silent chunk should produce no events
        let chunk = AudioChunk::new(vec![0.0; 1600], 16000, 1);
        let events = streamer.process_chunk(&chunk).await.unwrap();
        assert!(events.is_empty());
    }

    #[tokio::test]
    async fn test_streaming_without_vad_speech() {
        let transcriber = Arc::new(StubTranscriber::new(
            "hello world".to_string(),
            bbb_types::Language::En,
        ));
        let mut streamer =
            StreamingTranscriber::without_vad(StreamingConfig::default(), transcriber);

        // Non-silent chunk should produce a transcription
        let samples: Vec<f32> = (0..1600).map(|i| (i as f32 * 0.01).sin() * 0.5).collect();
        let chunk = AudioChunk::new(samples, 16000, 1);
        let events = streamer.process_chunk(&chunk).await.unwrap();
        assert_eq!(events.len(), 1);
        match &events[0] {
            StreamingEvent::FinalTranscription(t) => {
                assert_eq!(t.text, "hello world");
            }
            _ => panic!("Expected FinalTranscription"),
        }
    }

    #[test]
    fn test_streaming_has_vad_without_vad() {
        let transcriber = Arc::new(StubTranscriber::new(
            "test".to_string(),
            bbb_types::Language::En,
        ));
        let streamer = StreamingTranscriber::without_vad(StreamingConfig::default(), transcriber);
        assert!(!streamer.has_vad());
    }

    #[test]
    fn test_streaming_event_variants() {
        let _partial = StreamingEvent::PartialTranscription(Transcription::new(
            "partial".to_string(),
            bbb_types::Language::En,
        ));
        let _final_t = StreamingEvent::FinalTranscription(Transcription::new(
            "final".to_string(),
            bbb_types::Language::En,
        ));
        let _started = StreamingEvent::SpeechStarted { timestamp_ms: 100 };
        let _ended = StreamingEvent::SpeechEnded { timestamp_ms: 500 };
    }
}
