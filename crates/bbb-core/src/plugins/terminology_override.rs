//! Terminology override plugin — replaces custom terms in translations

use crate::plugin::{Plugin, PluginCapability, PluginManifest};
use bbb_translate::Translation;
use std::collections::HashMap;

/// A plugin that replaces domain-specific terminology in translations
pub struct TerminologyOverride {
    manifest: PluginManifest,
    /// Maps original terms to replacement terms
    replacements: HashMap<String, String>,
}

impl TerminologyOverride {
    /// Create a new terminology override plugin
    pub fn new(replacements: HashMap<String, String>) -> Self {
        Self {
            manifest: PluginManifest {
                name: "terminology-override".to_string(),
                version: "1.0.0".to_string(),
                capabilities: vec![PluginCapability::TranslationHook],
                is_wasm: false,
            },
            replacements,
        }
    }

    /// Create an empty override (add terms later)
    pub fn empty() -> Self {
        Self::new(HashMap::new())
    }

    /// Add a terminology replacement
    pub fn add_replacement(&mut self, from: String, to: String) {
        self.replacements.insert(from, to);
    }

    fn apply_replacements(&self, text: &str) -> String {
        let mut result = text.to_string();
        for (from, to) in &self.replacements {
            result = result.replace(from.as_str(), to.as_str());
        }
        result
    }
}

impl Plugin for TerminologyOverride {
    fn manifest(&self) -> &PluginManifest {
        &self.manifest
    }

    fn on_translation(&self, translation: &Translation) -> Option<String> {
        let replaced = self.apply_replacements(&translation.text);
        if replaced != translation.text {
            Some(replaced)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_terminology_replacement() {
        let mut replacements = HashMap::new();
        replacements.insert("machine learning".to_string(), "ML".to_string());
        replacements.insert("artificial intelligence".to_string(), "AI".to_string());

        let plugin = TerminologyOverride::new(replacements);
        let result =
            plugin.apply_replacements("We use machine learning and artificial intelligence");
        assert_eq!(result, "We use ML and AI");
    }

    #[test]
    fn test_no_replacement() {
        let plugin = TerminologyOverride::empty();
        let result = plugin.apply_replacements("Hello world");
        assert_eq!(result, "Hello world");
    }

    #[test]
    fn test_add_replacement() {
        let mut plugin = TerminologyOverride::empty();
        plugin.add_replacement(
            "API".to_string(),
            "Application Programming Interface".to_string(),
        );
        let result = plugin.apply_replacements("Use the API");
        assert_eq!(result, "Use the Application Programming Interface");
    }

    #[test]
    fn test_plugin_trait_translation() {
        let mut replacements = HashMap::new();
        replacements.insert("test".to_string(), "TEST".to_string());
        let plugin = TerminologyOverride::new(replacements);

        let t = Translation {
            text: "This is a test".to_string(),
            source_language: bbb_types::Language::En,
            target_language: bbb_types::Language::Es,
            confidence: 0.9,
            alternatives: vec![],
        };
        let result = plugin.on_translation(&t);
        assert_eq!(result, Some("This is a TEST".to_string()));
    }
}
