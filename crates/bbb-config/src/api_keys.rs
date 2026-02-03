//! API key management with secure storage

use crate::{Error, Result};
use keyring::Entry;
use serde::{Deserialize, Serialize};

/// Service name for keyring
const KEYRING_SERVICE: &str = "com.blahblahblah.apikeys";

/// API key types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKeyType {
    OpenAI,
    DeepL,
    ElevenLabs,
    Custom(String),
}

impl ApiKeyType {
    /// Get the keyring username for this key type
    fn keyring_username(&self) -> String {
        match self {
            ApiKeyType::OpenAI => "openai".to_string(),
            ApiKeyType::DeepL => "deepl".to_string(),
            ApiKeyType::ElevenLabs => "elevenlabs".to_string(),
            ApiKeyType::Custom(name) => format!("custom_{}", name),
        }
    }

    /// Get display name
    pub fn display_name(&self) -> String {
        match self {
            ApiKeyType::OpenAI => "OpenAI".to_string(),
            ApiKeyType::DeepL => "DeepL".to_string(),
            ApiKeyType::ElevenLabs => "ElevenLabs".to_string(),
            ApiKeyType::Custom(name) => name.clone(),
        }
    }
}

/// Secure API key storage
pub struct ApiKeyStore;

impl ApiKeyStore {
    /// Store an API key securely
    pub fn set(key_type: ApiKeyType, api_key: &str) -> Result<()> {
        let entry = Entry::new(KEYRING_SERVICE, &key_type.keyring_username())
            .map_err(|e| Error::Keyring(e.to_string()))?;

        entry
            .set_password(api_key)
            .map_err(|e| Error::Keyring(e.to_string()))?;

        Ok(())
    }

    /// Retrieve an API key
    pub fn get(key_type: &ApiKeyType) -> Result<Option<String>> {
        let entry = match Entry::new(KEYRING_SERVICE, &key_type.keyring_username()) {
            Ok(e) => e,
            Err(_) => return Ok(None),
        };

        match entry.get_password() {
            Ok(key) => Ok(Some(key)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(Error::Keyring(e.to_string())),
        }
    }

    /// Delete an API key
    pub fn delete(key_type: &ApiKeyType) -> Result<()> {
        let entry = Entry::new(KEYRING_SERVICE, &key_type.keyring_username())
            .map_err(|e| Error::Keyring(e.to_string()))?;

        entry
            .delete_credential()
            .map_err(|e| Error::Keyring(e.to_string()))?;

        Ok(())
    }

    /// Check if an API key exists
    pub fn exists(key_type: &ApiKeyType) -> bool {
        Self::get(key_type).map(|k| k.is_some()).unwrap_or(false)
    }

    /// Get all stored API keys (only their types, not values)
    pub fn list_stored() -> Vec<ApiKeyType> {
        let mut stored = Vec::new();

        for key_type in [
            ApiKeyType::OpenAI,
            ApiKeyType::DeepL,
            ApiKeyType::ElevenLabs,
        ] {
            if Self::exists(&key_type) {
                stored.push(key_type);
            }
        }

        stored
    }
}

/// API key info for display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyInfo {
    /// Key type
    pub key_type: String,
    /// Display name
    pub display_name: String,
    /// Whether the key is set
    pub is_set: bool,
    /// Last 4 characters of the key (if set)
    pub key_preview: Option<String>,
}

impl ApiKeyInfo {
    /// Get info for all API key types
    pub fn all() -> Vec<Self> {
        vec![
            Self::for_type(ApiKeyType::OpenAI),
            Self::for_type(ApiKeyType::DeepL),
            Self::for_type(ApiKeyType::ElevenLabs),
        ]
    }

    /// Get info for a specific key type
    fn for_type(key_type: ApiKeyType) -> Self {
        let is_set = ApiKeyStore::exists(&key_type);
        let key_preview = if is_set {
            ApiKeyStore::get(&key_type)
                .ok()
                .flatten()
                .map(|k| {
                    if k.len() > 4 {
                        format!("...{}", &k[k.len() - 4..])
                    } else {
                        "****".to_string()
                    }
                })
        } else {
            None
        };

        Self {
            key_type: match &key_type {
                ApiKeyType::OpenAI => "openai".to_string(),
                ApiKeyType::DeepL => "deepl".to_string(),
                ApiKeyType::ElevenLabs => "elevenlabs".to_string(),
                ApiKeyType::Custom(s) => s.clone(),
            },
            display_name: key_type.display_name(),
            is_set,
            key_preview,
        }
    }
}
