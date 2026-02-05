//! DeepL API translation

use crate::{Error, Result, Translation, Translator};
use async_trait::async_trait;
use bbb_types::Language;
use serde::Deserialize;

/// DeepL API translator
pub struct DeepLTranslator {
    api_key: String,
    api_url: String,
    client: reqwest::Client,
}

impl DeepLTranslator {
    /// Create a new DeepL translator
    pub fn new(api_key: String) -> Self {
        // Determine if this is a free or pro API key
        let api_url = if api_key.ends_with(":fx") {
            "https://api-free.deepl.com/v2/translate".to_string()
        } else {
            "https://api.deepl.com/v2/translate".to_string()
        };

        Self {
            api_key,
            api_url,
            client: reqwest::Client::new(),
        }
    }

    /// Create with custom API URL (for self-hosted)
    pub fn with_url(api_key: String, api_url: String) -> Self {
        Self {
            api_key,
            api_url,
            client: reqwest::Client::new(),
        }
    }

    /// Convert our Language to DeepL language code
    fn to_deepl_code(lang: &Language) -> Option<String> {
        match lang {
            Language::En => Some("EN".to_string()),
            Language::Es => Some("ES".to_string()),
            Language::Fr => Some("FR".to_string()),
            Language::De => Some("DE".to_string()),
            Language::It => Some("IT".to_string()),
            Language::Pt => Some("PT".to_string()),
            Language::Ru => Some("RU".to_string()),
            Language::Zh => Some("ZH".to_string()),
            Language::Ja => Some("JA".to_string()),
            Language::Nl => Some("NL".to_string()),
            Language::Pl => Some("PL".to_string()),
            Language::Tr => Some("TR".to_string()),
            Language::Auto => None,
            _ => Some(lang.as_code().to_uppercase()),
        }
    }
}

#[async_trait]
impl Translator for DeepLTranslator {
    async fn translate(&self, text: &str, from: &Language, to: &Language) -> Result<Translation> {
        let target_lang =
            Self::to_deepl_code(to).ok_or_else(|| Error::UnsupportedLanguagePair {
                from: from.as_code(),
                to: to.as_code(),
            })?;

        // Get source language if specified (not auto)
        let source_lang = if *from != Language::Auto {
            Self::to_deepl_code(from)
        } else {
            None
        };

        let mut params = vec![("text", text), ("target_lang", &target_lang)];
        if let Some(ref sl) = source_lang {
            params.push(("source_lang", sl));
        }

        let response = self
            .client
            .post(&self.api_url)
            .header("Authorization", format!("DeepL-Auth-Key {}", self.api_key))
            .form(&params)
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(Error::ApiError(format!("DeepL API error: {}", error_text)));
        }

        let result: DeepLResponse = response.json().await?;

        if let Some(translation) = result.translations.first() {
            Ok(Translation {
                text: translation.text.clone(),
                source_language: from.clone(),
                target_language: to.clone(),
                confidence: 1.0,
                alternatives: result
                    .translations
                    .iter()
                    .skip(1)
                    .map(|t| t.text.clone())
                    .collect(),
            })
        } else {
            Err(Error::TranslationFailed(
                "No translation returned".to_string(),
            ))
        }
    }

    fn supports(&self, from: &Language, to: &Language) -> bool {
        Self::to_deepl_code(to).is_some()
            && (*from == Language::Auto || Self::to_deepl_code(from).is_some())
    }

    async fn is_ready(&self) -> bool {
        !self.api_key.is_empty()
    }

    fn name(&self) -> &str {
        "DeepL"
    }
}

/// DeepL API response
#[derive(Debug, Deserialize)]
struct DeepLResponse {
    translations: Vec<DeepLTranslation>,
}

/// DeepL translation entry
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct DeepLTranslation {
    detected_source_language: Option<String>,
    text: String,
}
