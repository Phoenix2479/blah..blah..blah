//! Local Piper TTS

use crate::{Error, Result, SynthesizedAudio, TextToSpeech, TtsVoice};
use async_trait::async_trait;
use std::path::PathBuf;

/// Piper TTS engine
pub struct PiperTts {
    piper_path: PathBuf,
    models_dir: PathBuf,
    default_voice: Option<String>,
}

impl PiperTts {
    /// Create a new Piper TTS instance
    pub fn new(piper_path: PathBuf, models_dir: PathBuf) -> Self {
        Self {
            piper_path,
            models_dir,
            default_voice: None,
        }
    }

    /// Create with default paths
    pub fn with_defaults() -> Self {
        let models_dir = dirs::data_dir()
            .map(|d| d.join("blah-blah-blah/piper-voices"))
            .unwrap_or_else(|| PathBuf::from("./piper-voices"));

        Self {
            piper_path: PathBuf::from("piper"),
            models_dir,
            default_voice: None,
        }
    }

    /// Set default voice
    pub fn with_default_voice(mut self, voice: impl Into<String>) -> Self {
        self.default_voice = Some(voice.into());
        self
    }

    /// Get model path for a voice
    fn voice_model_path(&self, voice_id: &str) -> PathBuf {
        self.models_dir.join(format!("{}.onnx", voice_id))
    }

    /// Check if voice model exists
    fn voice_exists(&self, voice_id: &str) -> bool {
        self.voice_model_path(voice_id).exists()
    }

    /// Get available voices from models directory
    async fn discover_voices(&self) -> Result<Vec<TtsVoice>> {
        let mut voices = Vec::new();

        if !self.models_dir.exists() {
            return Ok(voices);
        }

        let mut entries = tokio::fs::read_dir(&self.models_dir).await?;

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.extension().map(|e| e == "onnx").unwrap_or(false) {
                let voice_id = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown")
                    .to_string();

                // Parse voice info from filename (e.g., "en_US-lessac-medium")
                let parts: Vec<&str> = voice_id.split('-').collect();
                let language = parts.first().map(|s| s.to_string()).unwrap_or_default();
                let name = parts
                    .get(1)
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| voice_id.clone());

                voices.push(TtsVoice {
                    id: voice_id,
                    name,
                    languages: vec![language],
                    gender: None,
                    is_local: true,
                });
            }
        }

        Ok(voices)
    }
}

#[async_trait]
impl TextToSpeech for PiperTts {
    async fn synthesize(&self, text: &str, voice: &TtsVoice) -> Result<SynthesizedAudio> {
        if !self.voice_exists(&voice.id) {
            return Err(Error::VoiceNotFound(voice.id.clone()));
        }

        let model_path = self.voice_model_path(&voice.id);
        let json_path = model_path.with_extension("json");

        // Create temp files for input/output
        let input_file = tempfile::NamedTempFile::with_suffix(".txt")?;
        let output_file = tempfile::NamedTempFile::with_suffix(".wav")?;

        tokio::fs::write(input_file.path(), text).await?;

        // Run piper
        let output = tokio::process::Command::new(&self.piper_path)
            .arg("--model")
            .arg(&model_path)
            .arg("--config")
            .arg(&json_path)
            .arg("--input")
            .arg(input_file.path())
            .arg("--output_file")
            .arg(output_file.path())
            .output()
            .await
            .map_err(|e| Error::SynthesisFailed(format!("Failed to run piper: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::SynthesisFailed(format!("Piper failed: {}", stderr)));
        }

        // Read output WAV file
        let wav_data = tokio::fs::read(output_file.path()).await?;
        let samples = wav_to_samples(&wav_data)?;

        // Estimate duration (at 22050 Hz typical for Piper)
        let sample_rate = 22050;
        let duration_ms = (samples.len() as u64 * 1000) / sample_rate as u64;

        Ok(SynthesizedAudio {
            samples,
            sample_rate,
            duration_ms,
        })
    }

    async fn list_voices(&self) -> Result<Vec<TtsVoice>> {
        self.discover_voices().await
    }

    async fn is_voice_available(&self, voice_id: &str) -> bool {
        self.voice_exists(voice_id)
    }

    async fn is_ready(&self) -> bool {
        // Check if piper binary exists
        which::which(&self.piper_path).is_ok()
    }

    fn name(&self) -> &str {
        "Piper"
    }
}

/// Convert WAV bytes to f32 samples
fn wav_to_samples(wav_data: &[u8]) -> Result<Vec<f32>> {
    use std::io::Cursor;

    let reader = hound::WavReader::new(Cursor::new(wav_data))
        .map_err(|e| Error::SynthesisFailed(format!("Invalid WAV: {}", e)))?;

    let spec = reader.spec();
    let mut samples = Vec::new();

    match spec.sample_format {
        hound::SampleFormat::Float => {
            for sample in reader.into_samples::<f32>() {
                samples.push(
                    sample.map_err(|e| Error::SynthesisFailed(format!("WAV read error: {}", e)))?,
                );
            }
        }
        hound::SampleFormat::Int => {
            let max_val = (1 << (spec.bits_per_sample - 1)) as f32;
            for sample in reader.into_samples::<i32>() {
                let s = sample
                    .map_err(|e| Error::SynthesisFailed(format!("WAV read error: {}", e)))?
                    as f32;
                samples.push(s / max_val);
            }
        }
    }

    Ok(samples)
}

/// Stub TTS for testing
pub struct StubTts {
    name: String,
}

impl StubTts {
    /// Create a stub TTS
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

#[async_trait]
impl TextToSpeech for StubTts {
    async fn synthesize(&self, _text: &str, _voice: &TtsVoice) -> Result<SynthesizedAudio> {
        // Generate a short sine wave as placeholder
        let sample_rate = 22050;
        let duration_ms = 500;
        let num_samples = (sample_rate as usize * duration_ms as usize) / 1000;
        let frequency = 440.0; // A4

        let samples: Vec<f32> = (0..num_samples)
            .map(|i| {
                let t = i as f32 / sample_rate as f32;
                (t * frequency * 2.0 * std::f32::consts::PI).sin() * 0.1
            })
            .collect();

        Ok(SynthesizedAudio {
            samples,
            sample_rate,
            duration_ms,
        })
    }

    async fn list_voices(&self) -> Result<Vec<TtsVoice>> {
        Ok(vec![TtsVoice {
            id: "stub".to_string(),
            name: "Stub Voice".to_string(),
            languages: vec!["en".to_string()],
            gender: Some(crate::Gender::Neutral),
            is_local: true,
        }])
    }

    async fn is_voice_available(&self, _voice_id: &str) -> bool {
        true
    }

    async fn is_ready(&self) -> bool {
        true
    }

    fn name(&self) -> &str {
        &self.name
    }
}
