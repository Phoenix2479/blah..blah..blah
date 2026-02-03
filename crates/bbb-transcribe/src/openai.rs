//! OpenAI Whisper API transcription

use crate::{Error, Result, Transcriber, Transcription};
use async_trait::async_trait;
use bbb_audio::AudioChunk;
use bbb_types::Language;
use serde::Deserialize;

/// OpenAI Whisper API transcriber
pub struct OpenAiTranscriber {
    api_key: String,
    language: Option<Language>,
    client: reqwest::Client,
}

impl OpenAiTranscriber {
    /// Create a new OpenAI transcriber
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            language: None,
            client: reqwest::Client::new(),
        }
    }

    /// Set language hint
    pub fn with_language(mut self, language: Language) -> Self {
        self.language = Some(language);
        self
    }

    /// Transcribe audio using OpenAI API
    pub async fn transcribe_audio(&self, audio: &AudioChunk) -> Result<TranscriptionResponse> {
        let wav_data = crate::audio_to_wav(audio)?;

        let form = reqwest::multipart::Form::new()
            .part(
                "file",
                reqwest::multipart::Part::bytes(wav_data)
                    .file_name("audio.wav")
                    .mime_str("audio/wav")
                    .map_err(|e| Error::ApiError(e.to_string()))?,
            )
            .text("model", "whisper-1");

        // Add language hint if specified
        let form = if let Some(lang) = &self.language {
            form.text("language", lang.as_code())
        } else {
            form
        };

        let response = self
            .client
            .post("https://api.openai.com/v1/audio/transcriptions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .multipart(form)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(Error::ApiError(format!("OpenAI API error: {}", error_text)));
        }

        let result: TranscriptionResponse = response.json().await?;
        Ok(result)
    }
}

#[async_trait]
impl Transcriber for OpenAiTranscriber {
    async fn transcribe(&self, audio: &AudioChunk) -> Result<Transcription> {
        let response = self.transcribe_audio(audio).await?;

        // Detect language from response or use hint
        let language = if let Some(lang) = &self.language {
            lang.clone()
        } else {
            // Try to parse language from response if available
            Language::Auto
        };

        Ok(Transcription {
            text: response.text,
            language,
            confidence: 1.0,
            start_ms: 0,
            end_ms: audio.duration_ms,
            words: Vec::new(),
        })
    }

    async fn is_ready(&self) -> bool {
        !self.api_key.is_empty()
    }

    fn language(&self) -> Option<Language> {
        self.language.clone()
    }
}

/// OpenAI transcription response
#[derive(Debug, Deserialize)]
pub struct TranscriptionResponse {
    pub text: String,
}
