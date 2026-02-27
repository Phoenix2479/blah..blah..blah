//! Plugin system for extending the translation pipeline
//!
//! Provides a `Plugin` trait that can hook into pipeline events
//! and a `PluginManager` to coordinate plugin dispatch.

use crate::pipeline::PipelineEvent;
use bbb_audio::AudioChunk;
use bbb_transcribe::Transcription;
use bbb_translate::Translation;
use std::sync::Arc;
use tracing::{debug, error, info};

/// Capabilities a plugin can declare
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginCapability {
    /// Can filter/modify audio before transcription
    AudioFilter,
    /// Can filter/modify transcription results
    TranscriptionFilter,
    /// Can hook into translation results
    TranslationHook,
    /// Listens to all pipeline events
    EventListener,
    /// Exports data (SRT, WebVTT, WebSocket, etc.)
    Export,
}

/// Metadata about a plugin
#[derive(Debug, Clone)]
pub struct PluginManifest {
    /// Unique plugin name
    pub name: String,
    /// Plugin version
    pub version: String,
    /// Declared capabilities
    pub capabilities: Vec<PluginCapability>,
    /// Whether this is a WASM plugin
    pub is_wasm: bool,
}

/// The plugin trait — implement this to extend the pipeline
#[allow(unused_variables)]
pub trait Plugin: Send + Sync {
    /// Get plugin metadata
    fn manifest(&self) -> &PluginManifest;

    /// Called when the pipeline starts
    fn on_pipeline_start(&self) {}

    /// Called when the pipeline stops
    fn on_pipeline_stop(&self) {}

    /// Called with each audio chunk before transcription
    /// Return modified audio or None to pass through unchanged
    fn on_audio(&self, chunk: &AudioChunk) -> Option<AudioChunk> {
        None
    }

    /// Called with transcription result before translation
    /// Return modified text or None to pass through unchanged
    fn on_transcription(&self, transcription: &Transcription) -> Option<String> {
        None
    }

    /// Called with translation result
    /// Return modified text or None to pass through unchanged
    fn on_translation(&self, translation: &Translation) -> Option<String> {
        None
    }

    /// Called for every pipeline event
    fn on_event(&self, event: &PipelineEvent) {}
}

/// Manages registered plugins and dispatches events to them
pub struct PluginManager {
    plugins: Vec<Arc<dyn Plugin>>,
}

impl PluginManager {
    /// Create a new empty plugin manager
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
        }
    }

    /// Register a native plugin
    pub fn register(&mut self, plugin: Arc<dyn Plugin>) {
        let name = plugin.manifest().name.clone();
        info!(
            "Registering plugin: {} v{}",
            name,
            plugin.manifest().version
        );
        self.plugins.push(plugin);
    }

    /// Unregister a plugin by name
    pub fn unregister(&mut self, name: &str) {
        self.plugins.retain(|p| p.manifest().name != name);
        info!("Unregistered plugin: {}", name);
    }

    /// Get list of registered plugins
    pub fn list(&self) -> Vec<&PluginManifest> {
        self.plugins.iter().map(|p| p.manifest()).collect()
    }

    /// Dispatch pipeline start to all plugins
    pub fn dispatch_start(&self) {
        for plugin in &self.plugins {
            if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                plugin.on_pipeline_start();
            })) {
                error!(
                    "Plugin '{}' panicked on start: {:?}",
                    plugin.manifest().name,
                    e
                );
            }
        }
    }

    /// Dispatch pipeline stop to all plugins
    pub fn dispatch_stop(&self) {
        for plugin in &self.plugins {
            if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                plugin.on_pipeline_stop();
            })) {
                error!(
                    "Plugin '{}' panicked on stop: {:?}",
                    plugin.manifest().name,
                    e
                );
            }
        }
    }

    /// Dispatch audio through all AudioFilter plugins
    /// Returns the possibly-modified audio chunk
    pub fn dispatch_audio(&self, chunk: &AudioChunk) -> AudioChunk {
        let mut current = chunk.clone();
        for plugin in &self.plugins {
            if plugin
                .manifest()
                .capabilities
                .contains(&PluginCapability::AudioFilter)
            {
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    plugin.on_audio(&current)
                })) {
                    Ok(Some(modified)) => {
                        debug!("Plugin '{}' modified audio", plugin.manifest().name);
                        current = modified;
                    }
                    Ok(None) => {}
                    Err(e) => {
                        error!(
                            "Plugin '{}' panicked on audio: {:?}",
                            plugin.manifest().name,
                            e
                        );
                    }
                }
            }
        }
        current
    }

    /// Dispatch transcription through all TranscriptionFilter plugins
    /// Returns the possibly-modified transcription text
    pub fn dispatch_transcription(&self, transcription: &Transcription) -> String {
        let mut text = transcription.text.clone();
        for plugin in &self.plugins {
            if plugin
                .manifest()
                .capabilities
                .contains(&PluginCapability::TranscriptionFilter)
            {
                let t = Transcription {
                    text: text.clone(),
                    ..transcription.clone()
                };
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    plugin.on_transcription(&t)
                })) {
                    Ok(Some(modified)) => {
                        debug!("Plugin '{}' modified transcription", plugin.manifest().name);
                        text = modified;
                    }
                    Ok(None) => {}
                    Err(e) => {
                        error!(
                            "Plugin '{}' panicked on transcription: {:?}",
                            plugin.manifest().name,
                            e
                        );
                    }
                }
            }
        }
        text
    }

    /// Dispatch translation through all TranslationHook plugins
    /// Returns the possibly-modified translation text
    pub fn dispatch_translation(&self, translation: &Translation) -> String {
        let mut text = translation.text.clone();
        for plugin in &self.plugins {
            if plugin
                .manifest()
                .capabilities
                .contains(&PluginCapability::TranslationHook)
                || plugin
                    .manifest()
                    .capabilities
                    .contains(&PluginCapability::Export)
            {
                let t = Translation {
                    text: text.clone(),
                    ..translation.clone()
                };
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    plugin.on_translation(&t)
                })) {
                    Ok(Some(modified)) => {
                        debug!("Plugin '{}' modified translation", plugin.manifest().name);
                        text = modified;
                    }
                    Ok(None) => {}
                    Err(e) => {
                        error!(
                            "Plugin '{}' panicked on translation: {:?}",
                            plugin.manifest().name,
                            e
                        );
                    }
                }
            }
        }
        text
    }

    /// Dispatch a pipeline event to all EventListener plugins
    pub fn dispatch_event(&self, event: &PipelineEvent) {
        for plugin in &self.plugins {
            if plugin
                .manifest()
                .capabilities
                .contains(&PluginCapability::EventListener)
                || plugin
                    .manifest()
                    .capabilities
                    .contains(&PluginCapability::Export)
            {
                if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    plugin.on_event(event);
                })) {
                    error!(
                        "Plugin '{}' panicked on event: {:?}",
                        plugin.manifest().name,
                        e
                    );
                }
            }
        }
    }

    /// Number of registered plugins
    pub fn count(&self) -> usize {
        self.plugins.len()
    }
}

impl Default for PluginManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockPlugin {
        manifest: PluginManifest,
    }

    impl MockPlugin {
        fn new(name: &str, capabilities: Vec<PluginCapability>) -> Self {
            Self {
                manifest: PluginManifest {
                    name: name.to_string(),
                    version: "1.0".to_string(),
                    capabilities,
                    is_wasm: false,
                },
            }
        }
    }

    impl Plugin for MockPlugin {
        fn manifest(&self) -> &PluginManifest {
            &self.manifest
        }

        fn on_transcription(&self, t: &Transcription) -> Option<String> {
            Some(t.text.to_uppercase())
        }
    }

    #[test]
    fn test_plugin_manager_register() {
        let mut manager = PluginManager::new();
        assert_eq!(manager.count(), 0);

        let plugin = Arc::new(MockPlugin::new(
            "test",
            vec![PluginCapability::TranscriptionFilter],
        ));
        manager.register(plugin);
        assert_eq!(manager.count(), 1);
    }

    #[test]
    fn test_plugin_manager_unregister() {
        let mut manager = PluginManager::new();
        let plugin = Arc::new(MockPlugin::new("test", vec![]));
        manager.register(plugin);
        assert_eq!(manager.count(), 1);

        manager.unregister("test");
        assert_eq!(manager.count(), 0);
    }

    #[test]
    fn test_plugin_manager_list() {
        let mut manager = PluginManager::new();
        let plugin = Arc::new(MockPlugin::new("my-plugin", vec![PluginCapability::Export]));
        manager.register(plugin);

        let list = manager.list();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "my-plugin");
    }

    #[test]
    fn test_dispatch_transcription() {
        let mut manager = PluginManager::new();
        let plugin = Arc::new(MockPlugin::new(
            "upper",
            vec![PluginCapability::TranscriptionFilter],
        ));
        manager.register(plugin);

        let t = Transcription::new("hello world".to_string(), bbb_types::Language::En);
        let result = manager.dispatch_transcription(&t);
        assert_eq!(result, "HELLO WORLD");
    }

    #[test]
    fn test_dispatch_start_stop() {
        let mut manager = PluginManager::new();
        let plugin = Arc::new(MockPlugin::new("test", vec![]));
        manager.register(plugin);

        // Should not panic
        manager.dispatch_start();
        manager.dispatch_stop();
    }

    struct PanickingPlugin {
        manifest: PluginManifest,
    }

    impl Plugin for PanickingPlugin {
        fn manifest(&self) -> &PluginManifest {
            &self.manifest
        }

        fn on_pipeline_start(&self) {
            panic!("intentional panic for testing");
        }
    }

    #[test]
    fn test_plugin_panic_isolation() {
        let mut manager = PluginManager::new();
        let plugin = Arc::new(PanickingPlugin {
            manifest: PluginManifest {
                name: "panicker".to_string(),
                version: "1.0".to_string(),
                capabilities: vec![],
                is_wasm: false,
            },
        });
        manager.register(plugin);

        // Should not panic — error is caught
        manager.dispatch_start();
    }
}
