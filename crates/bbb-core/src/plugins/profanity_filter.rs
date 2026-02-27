//! Profanity filter plugin — replaces known profanity with asterisks

use crate::plugin::{Plugin, PluginCapability, PluginManifest};
use bbb_transcribe::Transcription;
use bbb_translate::Translation;
use std::collections::HashSet;

/// A plugin that filters profanity from transcriptions and translations
pub struct ProfanityFilter {
    manifest: PluginManifest,
    words: HashSet<String>,
}

impl ProfanityFilter {
    /// Create with default profanity word list
    pub fn new() -> Self {
        let mut words = HashSet::new();
        // A minimal default list — users can extend via config
        for w in &[
            "damn", "hell", "crap", "shit", "fuck", "ass", "bastard", "bitch",
        ] {
            words.insert(w.to_string());
        }

        Self {
            manifest: PluginManifest {
                name: "profanity-filter".to_string(),
                version: "1.0.0".to_string(),
                capabilities: vec![
                    PluginCapability::TranscriptionFilter,
                    PluginCapability::TranslationHook,
                ],
                is_wasm: false,
            },
            words,
        }
    }

    /// Create with custom word list
    pub fn with_words(words: Vec<String>) -> Self {
        let mut filter = Self::new();
        filter.words = words.into_iter().collect();
        filter
    }

    /// Add a word to the filter
    pub fn add_word(&mut self, word: String) {
        self.words.insert(word.to_lowercase());
    }

    fn censor_text(&self, text: &str) -> String {
        let mut result = text.to_string();
        for word in &self.words {
            let asterisks = "*".repeat(word.len());
            // Case-insensitive word-boundary replacement
            let lower = result.to_lowercase();
            let mut new_result = String::new();
            let mut last_end = 0;
            for (start, matched) in lower.match_indices(word.as_str()) {
                // Check word boundaries
                let before_ok = start == 0 || !lower.as_bytes()[start - 1].is_ascii_alphanumeric();
                let after_ok = start + matched.len() >= lower.len()
                    || !lower.as_bytes()[start + matched.len()].is_ascii_alphanumeric();
                if before_ok && after_ok {
                    new_result.push_str(&result[last_end..start]);
                    new_result.push_str(&asterisks);
                    last_end = start + word.len();
                }
            }
            new_result.push_str(&result[last_end..]);
            result = new_result;
        }
        result
    }
}

impl Default for ProfanityFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl Plugin for ProfanityFilter {
    fn manifest(&self) -> &PluginManifest {
        &self.manifest
    }

    fn on_transcription(&self, transcription: &Transcription) -> Option<String> {
        let censored = self.censor_text(&transcription.text);
        if censored != transcription.text {
            Some(censored)
        } else {
            None
        }
    }

    fn on_translation(&self, translation: &Translation) -> Option<String> {
        let censored = self.censor_text(&translation.text);
        if censored != translation.text {
            Some(censored)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profanity_filter_basic() {
        let filter = ProfanityFilter::new();
        let result = filter.censor_text("What the hell is going on");
        assert_eq!(result, "What the **** is going on");
    }

    #[test]
    fn test_profanity_filter_case_insensitive() {
        let filter = ProfanityFilter::new();
        let result = filter.censor_text("DAMN that was close");
        assert_eq!(result, "**** that was close");
    }

    #[test]
    fn test_profanity_filter_no_match() {
        let filter = ProfanityFilter::new();
        let result = filter.censor_text("Hello world");
        assert_eq!(result, "Hello world");
    }

    #[test]
    fn test_profanity_filter_multiple() {
        let filter = ProfanityFilter::new();
        let result = filter.censor_text("damn hell crap");
        assert_eq!(result, "**** **** ****");
    }

    #[test]
    fn test_custom_words() {
        let filter = ProfanityFilter::with_words(vec!["badword".to_string()]);
        let result = filter.censor_text("This is a badword test");
        assert_eq!(result, "This is a ******* test");
    }

    #[test]
    fn test_plugin_trait_transcription() {
        let filter = ProfanityFilter::new();
        let t = Transcription::new("What the hell".to_string(), bbb_types::Language::En);
        let result = filter.on_transcription(&t);
        assert_eq!(result, Some("What the ****".to_string()));
    }

    #[test]
    fn test_plugin_trait_no_change() {
        let filter = ProfanityFilter::new();
        let t = Transcription::new("Hello world".to_string(), bbb_types::Language::En);
        let result = filter.on_transcription(&t);
        assert!(result.is_none());
    }
}
