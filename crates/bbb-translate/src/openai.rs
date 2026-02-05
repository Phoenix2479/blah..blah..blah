//! OpenAI GPT translation

use crate::{Error, Result, Translation, Translator};
use async_trait::async_trait;
use bbb_types::Language;
use serde::{Deserialize, Serialize};

/// OpenAI GPT translator
pub struct OpenAiTranslator {
    api_key: String,
    model: String,
    client: reqwest::Client,
}

impl OpenAiTranslator {
    /// Create a new OpenAI translator
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            model: "gpt-4o-mini".to_string(),
            client: reqwest::Client::new(),
        }
    }

    /// Use a specific model
    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = model.into();
        self
    }

    /// Build the translation prompt
    fn build_prompt(&self, text: &str, from: &Language, to: &Language) -> String {
        let from_name = from.display_name();
        let to_name = to.display_name();

        if *from == Language::Auto {
            format!(
                "Translate the following text to {}. Only return the translation, no explanations:\n\n{}",
                to_name, text
            )
        } else {
            format!(
                "Translate the following text from {} to {}. Only return the translation, no explanations:\n\n{}",
                from_name, to_name, text
            )
        }
    }
}

#[async_trait]
impl Translator for OpenAiTranslator {
    async fn translate(&self, text: &str, from: &Language, to: &Language) -> Result<Translation> {
        let prompt = self.build_prompt(text, from, to);

        let request = OpenAIRequest {
            model: self.model.clone(),
            messages: vec![Message {
                role: "user".to_string(),
                content: prompt,
            }],
            temperature: 0.3,
            max_tokens: 1024,
        };

        let response = self
            .client
            .post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(Error::ApiError(format!("OpenAI API error: {}", error_text)));
        }

        let result: OpenAIResponse = response.json().await?;

        if let Some(choice) = result.choices.first() {
            Ok(Translation {
                text: choice.message.content.trim().to_string(),
                source_language: from.clone(),
                target_language: to.clone(),
                confidence: 1.0,
                alternatives: Vec::new(),
            })
        } else {
            Err(Error::TranslationFailed(
                "No translation returned".to_string(),
            ))
        }
    }

    fn supports(&self, _from: &Language, _to: &Language) -> bool {
        // GPT supports virtually all languages
        true
    }

    async fn is_ready(&self) -> bool {
        !self.api_key.is_empty()
    }

    fn name(&self) -> &str {
        "OpenAI GPT"
    }
}

/// OpenAI API request
#[derive(Debug, Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<Message>,
    temperature: f32,
    max_tokens: u32,
}

/// Chat message
#[derive(Debug, Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

/// OpenAI API response
#[derive(Debug, Deserialize)]
struct OpenAIResponse {
    choices: Vec<Choice>,
}

/// Response choice
#[derive(Debug, Deserialize)]
struct Choice {
    message: Message,
}
