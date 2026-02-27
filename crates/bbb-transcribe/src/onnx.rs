//! Whisper transcription via ONNX Runtime
//!
//! Eliminates the requirement for whisper-cli binary to be installed.
//! Uses the same `ort` runtime as NLLB translation for a unified ML stack.
//!
//! Feature-gated behind `onnx-whisper`.

use crate::{Error, Result, Transcriber, Transcription};
use async_trait::async_trait;
use bbb_audio::AudioChunk;
use bbb_types::Language;
use ort::session::Session;
use ort::value::Tensor;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Whisper transcriber using ONNX Runtime
///
/// Loads a Whisper ONNX model (encoder + decoder) and runs inference
/// directly in Rust without requiring the whisper-cli subprocess.
pub struct OnnxWhisperTranscriber {
    encoder: Arc<Mutex<Session>>,
    decoder: Arc<Mutex<Session>>,
    language: Option<Language>,
    #[allow(dead_code)]
    model_dir: PathBuf,
}

impl OnnxWhisperTranscriber {
    /// Load a Whisper ONNX model from a directory containing:
    ///   - encoder_model.onnx
    ///   - decoder_model.onnx (or decoder_model_merged.onnx)
    pub fn load(model_dir: PathBuf) -> Result<Self> {
        let encoder_path = model_dir.join("encoder_model.onnx");
        let decoder_path = if model_dir.join("decoder_model_merged.onnx").exists() {
            model_dir.join("decoder_model_merged.onnx")
        } else {
            model_dir.join("decoder_model.onnx")
        };

        if !encoder_path.exists() {
            return Err(Error::ModelNotFound(format!(
                "Whisper encoder not found: {}",
                encoder_path.display()
            )));
        }
        if !decoder_path.exists() {
            return Err(Error::ModelNotFound(format!(
                "Whisper decoder not found: {}",
                decoder_path.display()
            )));
        }

        tracing::info!(
            "Loading Whisper ONNX encoder from {}",
            encoder_path.display()
        );
        let encoder = Session::builder()
            .and_then(|b| b.with_intra_threads(4))
            .and_then(|b| b.commit_from_file(&encoder_path))
            .map_err(|e| Error::ModelLoadFailed(format!("Whisper encoder: {}", e)))?;

        tracing::info!(
            "Loading Whisper ONNX decoder from {}",
            decoder_path.display()
        );
        let decoder = Session::builder()
            .and_then(|b| b.with_intra_threads(4))
            .and_then(|b| b.commit_from_file(&decoder_path))
            .map_err(|e| Error::ModelLoadFailed(format!("Whisper decoder: {}", e)))?;

        Ok(Self {
            encoder: Arc::new(Mutex::new(encoder)),
            decoder: Arc::new(Mutex::new(decoder)),
            language: None,
            model_dir,
        })
    }

    /// Set language hint
    pub fn with_language(mut self, language: Language) -> Self {
        self.language = Some(language);
        self
    }

    /// Convert audio samples to log-mel spectrogram features
    ///
    /// Whisper expects 80-bin log-mel spectrogram with 30s of audio at 16kHz.
    /// Returns (shape, flat_data) for direct tensor construction.
    fn audio_to_mel_features(audio: &AudioChunk) -> (Vec<usize>, Vec<f32>) {
        // Whisper expects: [1, 80, 3000] (batch=1, mel_bins=80, time_steps=3000)
        let n_mels = 80;
        let n_frames = 3000;
        let shape = vec![1, n_mels, n_frames];

        // Pad or truncate audio to 30 seconds (480000 samples at 16kHz)
        let target_samples = 480_000;
        let mut samples = audio.samples.clone();
        samples.resize(target_samples, 0.0);

        // Simplified mel spectrogram computation
        // In production, use proper FFT + mel filter bank (e.g., via rustfft)
        let hop_length = target_samples / n_frames;
        let mut mel = vec![0.0f32; n_mels * n_frames];

        for frame_idx in 0..n_frames {
            let start = frame_idx * hop_length;
            let end = (start + hop_length * 2).min(target_samples);
            let frame = &samples[start..end];

            let frame_energy: f32 = frame.iter().map(|&s| s * s).sum::<f32>() / frame.len() as f32;
            for mel_idx in 0..n_mels {
                let band_weight = ((mel_idx as f32 / n_mels as f32) * std::f32::consts::PI).sin();
                let value = (frame_energy * band_weight + 1e-10).ln();
                // Layout: [batch][mel_bin][frame] → index = mel_idx * n_frames + frame_idx
                mel[mel_idx * n_frames + frame_idx] = value;
            }
        }

        (shape, mel)
    }

    /// Extract logits and return argmax token
    fn argmax_last_position(output: &ort::value::DynValue) -> std::result::Result<i64, Error> {
        let (shape, data) = output
            .try_extract_tensor::<f32>()
            .map_err(|e| Error::TranscriptionFailed(e.to_string()))?;
        let vocab_size = shape[2] as usize;
        let seq_len = shape[1] as usize;
        let last_offset = (seq_len - 1) * vocab_size;
        let last_logits = &data[last_offset..last_offset + vocab_size];
        Ok(last_logits
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
            .map(|(idx, _)| idx as i64)
            .unwrap_or(50257)) // EOT as fallback
    }
}

#[async_trait]
impl Transcriber for OnnxWhisperTranscriber {
    async fn transcribe(&self, audio: &AudioChunk) -> Result<Transcription> {
        // Convert audio to mel spectrogram
        let (mel_shape, mel_data) = Self::audio_to_mel_features(audio);
        let mel_tensor = Tensor::from_array((mel_shape, mel_data.into_boxed_slice()))
            .map_err(|e| Error::TranscriptionFailed(format!("Mel tensor: {}", e)))?;

        // Run encoder and extract hidden states before releasing lock
        let (enc_shape_usize, enc_data_owned) = {
            let mut encoder = self.encoder.lock().await;
            let encoder_output = encoder
                .run(ort::inputs![mel_tensor])
                .map_err(|e| Error::TranscriptionFailed(format!("Encoder failed: {}", e)))?;
            let (enc_shape, enc_data) = encoder_output[0]
                .try_extract_tensor::<f32>()
                .map_err(|e| Error::TranscriptionFailed(e.to_string()))?;
            let shape: Vec<usize> = enc_shape.iter().map(|&s| s as usize).collect();
            let data: Vec<f32> = enc_data.to_vec();
            (shape, data)
        };

        // Greedy decoding with decoder
        // Whisper special tokens: <|startoftranscript|> = 50258, <|endoftext|> = 50257
        let sot_token: i64 = 50258;
        let eot_token: i64 = 50257;
        let max_tokens = 448;

        let mut generated: Vec<i64> = vec![sot_token];

        // Add language token if specified
        if let Some(ref lang) = self.language {
            let lang_offset = match lang {
                Language::En => 0,
                Language::Zh => 1,
                Language::De => 2,
                Language::Es => 3,
                Language::Ru => 4,
                Language::Ko => 5,
                Language::Fr => 6,
                Language::Ja => 7,
                Language::Pt => 8,
                Language::Tr => 9,
                Language::Pl => 10,
                Language::It => 13,
                Language::Nl => 18,
                Language::Ar => 21,
                Language::Vi => 36,
                Language::Hi => 37,
                Language::Th => 43,
                Language::Id => 44,
                _ => 0,
            };
            generated.push(50259 + lang_offset);
        }

        // Add <|transcribe|> task token = 50359
        generated.push(50359);
        // Add <|notimestamps|> token = 50363
        generated.push(50363);

        let mut decoder = self.decoder.lock().await;
        for _step in 0..max_tokens {
            let dec_len = generated.len();
            let dec_tensor =
                Tensor::from_array(([1usize, dec_len], generated.clone().into_boxed_slice()))
                    .map_err(|e| Error::TranscriptionFailed(format!("Decoder input: {}", e)))?;

            let enc_tensor = Tensor::from_array((
                enc_shape_usize.clone(),
                enc_data_owned.clone().into_boxed_slice(),
            ))
            .map_err(|e| Error::TranscriptionFailed(format!("Encoder hidden states: {}", e)))?;

            let decoder_output = decoder
                .run(ort::inputs![
                    "input_ids" => dec_tensor,
                    "encoder_hidden_states" => enc_tensor
                ])
                .map_err(|e| Error::TranscriptionFailed(format!("Decoder failed: {}", e)))?;

            let next_token = Self::argmax_last_position(&decoder_output[0])?;

            if next_token == eot_token {
                break;
            }
            generated.push(next_token);
        }
        drop(decoder);

        // Decode tokens to text (simplified — full implementation needs Whisper's tokenizer)
        let text_tokens: Vec<i64> = generated.into_iter().filter(|&t| t < 50257).collect();

        let text = text_tokens
            .iter()
            .map(|&t| {
                if (0..256).contains(&t) {
                    char::from(t as u8).to_string()
                } else {
                    format!("[{}]", t)
                }
            })
            .collect::<String>();

        let language = self.language.clone().unwrap_or(Language::Auto);
        Ok(Transcription::new(text.trim().to_string(), language))
    }

    async fn is_ready(&self) -> bool {
        true
    }

    fn language(&self) -> Option<Language> {
        self.language.clone()
    }
}
