//! ElevenLabs TTS

use crate::{Error, Gender, Result, SynthesizedAudio, TextToSpeech, TtsVoice};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// ElevenLabs TTS client
pub struct ElevenLabsTts {
    api_key: String,
    client: reqwest::Client,
    base_url: String,
}

impl ElevenLabsTts {
    /// Create a new ElevenLabs TTS client
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            client: reqwest::Client::new(),
            base_url: "https://api.elevenlabs.io/v1".to_string(),
        }
    }

    /// Get voices from API
    async fn fetch_voices(&self) -> Result<Vec<TtsVoice>> {
        let response = self
            .client
            .get(format!("{}/voices", self.base_url))
            .header("xi-api-key", &self.api_key)
            .send()
            .await?;

        if !response.status().is_success() {
            let error = response.text().await?;
            return Err(Error::ApiError(format!("ElevenLabs API error: {}", error)));
        }

        let result: VoicesResponse = response.json().await?;

        let voices = result
            .voices
            .into_iter()
            .map(|v| TtsVoice {
                id: v.voice_id,
                name: v.name,
                languages: vec![v.labels.get("language").cloned().unwrap_or_default()],
                gender: v.labels.get("gender").map(|g| match g.as_str() {
                    "male" => Gender::Male,
                    "female" => Gender::Female,
                    _ => Gender::Neutral,
                }),
                is_local: false,
            })
            .collect();

        Ok(voices)
    }

    /// Synthesize speech
    async fn synthesize_speech(&self, text: &str, voice_id: &str) -> Result<Vec<u8>> {
        let request = TtsRequest {
            text: text.to_string(),
            model_id: "eleven_multilingual_v2".to_string(),
            voice_settings: Some(VoiceSettings {
                stability: 0.5,
                similarity_boost: 0.75,
            }),
        };

        let response = self
            .client
            .post(format!("{}/text-to-speech/{}", self.base_url, voice_id))
            .header("xi-api-key", &self.api_key)
            .header("Content-Type", "application/json")
            .header("Accept", "audio/mpeg")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let error = response.text().await?;
            return Err(Error::ApiError(format!("ElevenLabs API error: {}", error)));
        }

        let audio_data = response.bytes().await?;
        Ok(audio_data.to_vec())
    }
}

#[async_trait]
impl TextToSpeech for ElevenLabsTts {
    async fn synthesize(&self, text: &str, voice: &TtsVoice) -> Result<SynthesizedAudio> {
        let audio_data = self.synthesize_speech(text, &voice.id).await?;

        let (samples, sample_rate) = decode_mp3_to_pcm(&audio_data)
            .map_err(|e| Error::SynthesisFailed(format!("MP3 decode error: {}", e)))?;

        let duration_ms = if sample_rate > 0 {
            (samples.len() as u64 * 1000) / sample_rate as u64
        } else {
            0
        };

        Ok(SynthesizedAudio {
            samples,
            sample_rate,
            duration_ms,
        })
    }

    async fn list_voices(&self) -> Result<Vec<TtsVoice>> {
        self.fetch_voices().await
    }

    async fn is_voice_available(&self, voice_id: &str) -> bool {
        match self.fetch_voices().await {
            Ok(voices) => voices.iter().any(|v| v.id == voice_id),
            Err(_) => false,
        }
    }

    async fn is_ready(&self) -> bool {
        !self.api_key.is_empty()
    }

    fn name(&self) -> &str {
        "ElevenLabs"
    }
}

/// TTS request
#[derive(Debug, Serialize)]
struct TtsRequest {
    text: String,
    model_id: String,
    voice_settings: Option<VoiceSettings>,
}

/// Voice settings
#[derive(Debug, Serialize)]
struct VoiceSettings {
    stability: f32,
    similarity_boost: f32,
}

/// Voices API response
#[derive(Debug, Deserialize)]
struct VoicesResponse {
    voices: Vec<ElevenLabsVoice>,
}

/// ElevenLabs voice
#[derive(Debug, Deserialize)]
struct ElevenLabsVoice {
    voice_id: String,
    name: String,
    labels: std::collections::HashMap<String, String>,
}

/// Decode MP3 bytes to f32 PCM samples using symphonia (pure Rust, no C deps)
fn decode_mp3_to_pcm(mp3_bytes: &[u8]) -> std::result::Result<(Vec<f32>, u32), String> {
    use std::io::Cursor;
    use symphonia::core::audio::SampleBuffer;
    use symphonia::core::codecs::DecoderOptions;
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia::core::probe::Hint;

    let cursor = Cursor::new(mp3_bytes.to_vec());
    let mss = MediaSourceStream::new(Box::new(cursor), Default::default());

    let mut hint = Hint::new();
    hint.with_extension("mp3");

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| format!("probe failed: {}", e))?;

    let mut format = probed.format;
    let track = format
        .default_track()
        .ok_or_else(|| "no default track".to_string())?;
    let track_id = track.id;
    let sample_rate = track.codec_params.sample_rate.unwrap_or(44100);

    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| format!("codec init failed: {}", e))?;

    let mut all_samples = Vec::new();

    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(symphonia::core::errors::Error::IoError(ref e))
                if e.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(_) => break,
        };

        if packet.track_id() != track_id {
            continue;
        }

        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(_) => continue,
        };

        let spec = *decoded.spec();
        let num_frames = decoded.capacity();

        let mut sample_buf = SampleBuffer::<f32>::new(num_frames as u64, spec);
        sample_buf.copy_interleaved_ref(decoded);

        let samples = sample_buf.samples();

        // Convert to mono if stereo
        if spec.channels.count() > 1 {
            let ch = spec.channels.count();
            for frame in samples.chunks(ch) {
                let mono: f32 = frame.iter().sum::<f32>() / ch as f32;
                all_samples.push(mono);
            }
        } else {
            all_samples.extend_from_slice(samples);
        }
    }

    Ok((all_samples, sample_rate))
}
