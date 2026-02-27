//! Voice Activity Detection using Silero VAD ONNX model
//!
//! Processes 512-sample frames at 16kHz and uses hysteresis
//! for reliable speech onset/offset detection.

use crate::{AudioChunk, Error};
use ort::session::Session;
use tracing::{debug, trace};

/// Configuration for the VAD processor
#[derive(Debug, Clone)]
pub struct VadConfig {
    /// Probability threshold for speech detection (onset)
    pub threshold: f32,
    /// Negative threshold for speech end (offset) — hysteresis
    pub neg_threshold: f32,
    /// Minimum speech duration in milliseconds to emit a segment
    pub min_speech_duration_ms: u64,
    /// Silence duration in milliseconds before ending a speech segment
    pub silence_duration_ms: u64,
    /// Frame size in samples (must be 512 for Silero VAD at 16kHz)
    pub frame_size: usize,
    /// Sample rate (must be 16000)
    pub sample_rate: u32,
}

impl Default for VadConfig {
    fn default() -> Self {
        Self {
            threshold: 0.5,
            neg_threshold: 0.35,
            min_speech_duration_ms: 250,
            silence_duration_ms: 700,
            frame_size: 512,
            sample_rate: 16000,
        }
    }
}

/// A detected speech segment with audio data
#[derive(Debug, Clone)]
pub struct SpeechSegment {
    /// Start time in milliseconds from stream start
    pub start_ms: u64,
    /// End time in milliseconds from stream start
    pub end_ms: u64,
    /// Audio samples for this segment (16kHz mono f32)
    pub samples: Vec<f32>,
}

/// Events emitted by the VAD processor
#[derive(Debug, Clone)]
pub enum VadEvent {
    /// Speech onset detected
    SpeechStart { timestamp_ms: u64 },
    /// Speech offset detected — complete segment available
    SpeechEnd { segment: SpeechSegment },
    /// Speech is still ongoing (emitted periodically)
    SpeechContinuing { duration_ms: u64 },
}

/// Silero VAD processor wrapping the ONNX model
pub struct VadProcessor {
    session: Session,
    config: VadConfig,
    /// LSTM hidden state h tensor [2, 1, 64] as flat vec
    h_state: Vec<f32>,
    /// LSTM cell state c tensor [2, 1, 64] as flat vec
    c_state: Vec<f32>,
    /// Whether speech is currently detected
    is_speaking: bool,
    /// Accumulated speech samples for the current segment
    speech_buffer: Vec<f32>,
    /// Sample count since stream start
    total_samples: u64,
    /// Sample index where current speech started
    speech_start_sample: u64,
    /// Number of consecutive silence frames since last speech
    silence_frames: u64,
}

impl VadProcessor {
    /// Create a new VAD processor from an ONNX model path
    pub fn new(model_path: &std::path::Path, config: VadConfig) -> Result<Self, Error> {
        let session = Session::builder()
            .and_then(|b| b.with_intra_threads(1))
            .and_then(|b| b.commit_from_file(model_path))
            .map_err(|e| Error::VadInit(format!("Failed to load Silero VAD model: {}", e)))?;

        Ok(Self {
            session,
            config,
            h_state: vec![0.0f32; 128],
            c_state: vec![0.0f32; 128],
            is_speaking: false,
            speech_buffer: Vec::new(),
            total_samples: 0,
            speech_start_sample: 0,
            silence_frames: 0,
        })
    }

    /// Create with default config
    pub fn with_defaults(model_path: &std::path::Path) -> Result<Self, Error> {
        Self::new(model_path, VadConfig::default())
    }

    /// Process a chunk of audio and return any VAD events
    pub fn process(&mut self, chunk: &AudioChunk) -> Result<Vec<VadEvent>, Error> {
        let samples = if chunk.sample_rate != self.config.sample_rate || chunk.channels != 1 {
            // Resample/convert to mono 16kHz
            let mono = if chunk.channels > 1 {
                chunk.to_mono().samples.clone()
            } else {
                chunk.samples.clone()
            };
            if chunk.sample_rate != self.config.sample_rate {
                // Simple linear resampling for VAD — not high-fidelity but sufficient
                let ratio = self.config.sample_rate as f64 / chunk.sample_rate as f64;
                let new_len = (mono.len() as f64 * ratio) as usize;
                let mut resampled = Vec::with_capacity(new_len);
                for i in 0..new_len {
                    let src_idx = i as f64 / ratio;
                    let idx = src_idx as usize;
                    let frac = src_idx - idx as f64;
                    let sample = if idx + 1 < mono.len() {
                        mono[idx] * (1.0 - frac as f32) + mono[idx + 1] * frac as f32
                    } else if idx < mono.len() {
                        mono[idx]
                    } else {
                        0.0
                    };
                    resampled.push(sample);
                }
                resampled
            } else {
                mono
            }
        } else {
            chunk.samples.clone()
        };

        let mut events = Vec::new();
        let frame_size = self.config.frame_size;

        // Process in 512-sample frames
        for frame_start in (0..samples.len()).step_by(frame_size) {
            let frame_end = (frame_start + frame_size).min(samples.len());
            let mut frame = vec![0.0f32; frame_size];
            frame[..frame_end - frame_start].copy_from_slice(&samples[frame_start..frame_end]);

            let probability = self.run_frame(&frame)?;
            trace!("VAD frame probability: {:.3}", probability);

            self.total_samples += frame_size as u64;
            let current_ms = self.total_samples * 1000 / self.config.sample_rate as u64;

            if !self.is_speaking {
                if probability >= self.config.threshold {
                    // Speech onset
                    self.is_speaking = true;
                    self.speech_start_sample = self.total_samples - frame_size as u64;
                    self.speech_buffer.clear();
                    self.speech_buffer.extend_from_slice(&frame);
                    self.silence_frames = 0;

                    let start_ms = self.speech_start_sample * 1000 / self.config.sample_rate as u64;
                    debug!("VAD: Speech started at {}ms", start_ms);
                    events.push(VadEvent::SpeechStart {
                        timestamp_ms: start_ms,
                    });
                }
            } else {
                // Currently speaking
                self.speech_buffer.extend_from_slice(&frame);

                if probability < self.config.neg_threshold {
                    self.silence_frames += 1;
                    let silence_ms = self.silence_frames * frame_size as u64 * 1000
                        / self.config.sample_rate as u64;

                    if silence_ms >= self.config.silence_duration_ms {
                        // Speech offset
                        let start_ms =
                            self.speech_start_sample * 1000 / self.config.sample_rate as u64;
                        let duration_ms =
                            self.speech_buffer.len() as u64 * 1000 / self.config.sample_rate as u64;

                        if duration_ms >= self.config.min_speech_duration_ms {
                            debug!(
                                "VAD: Speech ended at {}ms (duration: {}ms)",
                                current_ms, duration_ms
                            );
                            events.push(VadEvent::SpeechEnd {
                                segment: SpeechSegment {
                                    start_ms,
                                    end_ms: start_ms + duration_ms,
                                    samples: std::mem::take(&mut self.speech_buffer),
                                },
                            });
                        } else {
                            debug!(
                                "VAD: Speech too short ({}ms < {}ms), discarding",
                                duration_ms, self.config.min_speech_duration_ms
                            );
                            self.speech_buffer.clear();
                        }

                        self.is_speaking = false;
                        self.silence_frames = 0;
                    }
                } else {
                    self.silence_frames = 0;

                    // Emit continuing event periodically (every ~2 seconds of speech)
                    let speech_duration_ms =
                        self.speech_buffer.len() as u64 * 1000 / self.config.sample_rate as u64;
                    if speech_duration_ms % 2000
                        < (frame_size as u64 * 1000 / self.config.sample_rate as u64)
                    {
                        events.push(VadEvent::SpeechContinuing {
                            duration_ms: speech_duration_ms,
                        });
                    }
                }
            }
        }

        Ok(events)
    }

    /// Run a single 512-sample frame through the Silero VAD model
    fn run_frame(&mut self, frame: &[f32]) -> Result<f32, Error> {
        use ort::value::TensorRef;

        let input_tensor = TensorRef::from_array_view(([1usize, self.config.frame_size], frame))
            .map_err(|e| Error::VadProcess(format!("Failed to create input tensor: {}", e)))?;

        let sr_data = [self.config.sample_rate as i64];
        let sr_tensor = TensorRef::from_array_view(([1usize], sr_data.as_slice()))
            .map_err(|e| Error::VadProcess(format!("Failed to create sr tensor: {}", e)))?;

        let h_tensor =
            TensorRef::from_array_view(([2usize, 1usize, 64usize], self.h_state.as_slice()))
                .map_err(|e| Error::VadProcess(format!("Failed to create h tensor: {}", e)))?;

        let c_tensor =
            TensorRef::from_array_view(([2usize, 1usize, 64usize], self.c_state.as_slice()))
                .map_err(|e| Error::VadProcess(format!("Failed to create c tensor: {}", e)))?;

        let outputs = self
            .session
            .run(ort::inputs![
                "input" => input_tensor,
                "sr" => sr_tensor,
                "h" => h_tensor,
                "c" => c_tensor,
            ])
            .map_err(|e| Error::VadProcess(format!("VAD inference failed: {}", e)))?;

        // Extract probability
        let (_, prob_data) = outputs["output"]
            .try_extract_tensor::<f32>()
            .map_err(|e| Error::VadProcess(format!("Failed to extract output: {}", e)))?;
        let probability = prob_data.first().copied().ok_or_else(|| {
            Error::VadProcess(
                "ONNX model returned empty output tensor for VAD probability".to_string(),
            )
        })?;

        // Update LSTM states — propagate errors instead of silently ignoring
        let (_, hn_data) = outputs["hn"]
            .try_extract_tensor::<f32>()
            .map_err(|e| Error::VadProcess(format!("Failed to extract hn state: {}", e)))?;
        if hn_data.len() == 128 {
            self.h_state = hn_data.to_vec();
        } else {
            return Err(Error::VadProcess(format!(
                "Unexpected hn state size: expected 128, got {}",
                hn_data.len()
            )));
        }

        let (_, cn_data) = outputs["cn"]
            .try_extract_tensor::<f32>()
            .map_err(|e| Error::VadProcess(format!("Failed to extract cn state: {}", e)))?;
        if cn_data.len() == 128 {
            self.c_state = cn_data.to_vec();
        } else {
            return Err(Error::VadProcess(format!(
                "Unexpected cn state size: expected 128, got {}",
                cn_data.len()
            )));
        }

        Ok(probability)
    }

    /// Reset the VAD state
    pub fn reset(&mut self) {
        self.h_state = vec![0.0f32; 128];
        self.c_state = vec![0.0f32; 128];
        self.is_speaking = false;
        self.speech_buffer.clear();
        self.total_samples = 0;
        self.speech_start_sample = 0;
        self.silence_frames = 0;
    }

    /// Whether speech is currently being detected
    pub fn is_speaking(&self) -> bool {
        self.is_speaking
    }

    /// Get current speech buffer samples (for partial transcription)
    pub fn current_speech_samples(&self) -> Option<&[f32]> {
        if self.is_speaking && !self.speech_buffer.is_empty() {
            Some(&self.speech_buffer)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vad_config_default() {
        let config = VadConfig::default();
        assert_eq!(config.threshold, 0.5);
        assert_eq!(config.neg_threshold, 0.35);
        assert_eq!(config.min_speech_duration_ms, 250);
        assert_eq!(config.silence_duration_ms, 700);
        assert_eq!(config.frame_size, 512);
        assert_eq!(config.sample_rate, 16000);
    }

    #[test]
    fn test_speech_segment() {
        let segment = SpeechSegment {
            start_ms: 1000,
            end_ms: 3000,
            samples: vec![0.1; 32000],
        };
        assert_eq!(segment.end_ms - segment.start_ms, 2000);
        assert_eq!(segment.samples.len(), 32000);
    }

    #[test]
    fn test_vad_event_variants() {
        let _start = VadEvent::SpeechStart { timestamp_ms: 100 };
        let _end = VadEvent::SpeechEnd {
            segment: SpeechSegment {
                start_ms: 100,
                end_ms: 500,
                samples: vec![],
            },
        };
        let _continuing = VadEvent::SpeechContinuing { duration_ms: 2000 };
    }
}
