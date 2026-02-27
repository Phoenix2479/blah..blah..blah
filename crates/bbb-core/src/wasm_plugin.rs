//! WASM plugin runtime using wasmtime
//!
//! Loads `.wasm` modules that implement the bbb plugin ABI:
//!
//! Guest exports:
//!   - `manifest() -> i32`  — returns ptr to JSON manifest in guest memory
//!   - `on_translation(ptr, len) -> i32` — receives JSON, returns ptr to modified text (0 = no change)
//!   - `on_transcription(ptr, len) -> i32` — receives JSON, returns ptr to modified text (0 = no change)
//!   - `on_event(ptr, len)` — receives JSON pipeline event
//!   - `alloc(size) -> i32` — allocate bytes in guest memory
//!   - `dealloc(ptr, len)` — free allocated bytes

use crate::error::Error;
use crate::pipeline::PipelineEvent;
use crate::plugin::{Plugin, PluginCapability, PluginManifest};
use bbb_transcribe::Transcription;
use bbb_translate::Translation;
use std::path::Path;
use std::sync::Mutex;
use tracing::{debug, error, warn};
use wasmtime::{Engine, Instance, Linker, Module, Store, TypedFunc};

/// A plugin loaded from a WASM module
pub struct WasmPlugin {
    manifest: PluginManifest,
    store: Mutex<Store<()>>,
    instance: Instance,
    // Cached function handles
    fn_on_translation: Option<TypedFunc<(i32, i32), i32>>,
    fn_on_transcription: Option<TypedFunc<(i32, i32), i32>>,
    fn_on_event: Option<TypedFunc<(i32, i32), ()>>,
    fn_alloc: TypedFunc<i32, i32>,
}

impl std::fmt::Debug for WasmPlugin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WasmPlugin")
            .field("manifest", &self.manifest)
            .finish_non_exhaustive()
    }
}

// Safety: wasmtime Store is Send when the stored data is Send (we use ()).
// The Mutex protects concurrent access to the Store.
unsafe impl Send for WasmPlugin {}
unsafe impl Sync for WasmPlugin {}

impl WasmPlugin {
    /// Write a byte slice into guest memory, returning the guest pointer
    fn write_to_guest(&self, store: &mut Store<()>, data: &[u8]) -> Result<i32, Error> {
        let ptr = self
            .fn_alloc
            .call(&mut *store, data.len() as i32)
            .map_err(|e| Error::Plugin {
                plugin: self.manifest.name.clone(),
                message: format!("alloc failed: {}", e),
            })?;

        let memory = self
            .instance
            .get_memory(&mut *store, "memory")
            .ok_or_else(|| Error::Plugin {
                plugin: self.manifest.name.clone(),
                message: "WASM module has no 'memory' export".to_string(),
            })?;

        let mem_data = memory.data_mut(&mut *store);
        let start = ptr as usize;
        let end = start + data.len();
        if end > mem_data.len() {
            return Err(Error::Plugin {
                plugin: self.manifest.name.clone(),
                message: "Guest memory overflow".to_string(),
            });
        }
        mem_data[start..end].copy_from_slice(data);
        Ok(ptr)
    }

    /// Read a NUL-terminated or length-prefixed string from guest memory at `ptr`.
    /// The convention: the first 4 bytes at `ptr` are the length (little-endian u32),
    /// followed by the UTF-8 string bytes.
    fn read_string_from_guest(&self, store: &mut Store<()>, ptr: i32) -> Result<String, Error> {
        let memory = self
            .instance
            .get_memory(&mut *store, "memory")
            .ok_or_else(|| Error::Plugin {
                plugin: self.manifest.name.clone(),
                message: "WASM module has no 'memory' export".to_string(),
            })?;

        let mem_data = memory.data(&*store);
        let start = ptr as usize;

        // Read 4-byte length prefix
        if start + 4 > mem_data.len() {
            return Err(Error::Plugin {
                plugin: self.manifest.name.clone(),
                message: "Invalid guest pointer: length prefix out of bounds".to_string(),
            });
        }
        let len = u32::from_le_bytes(mem_data[start..start + 4].try_into().unwrap()) as usize;
        let str_start = start + 4;
        let str_end = str_start + len;

        if str_end > mem_data.len() {
            return Err(Error::Plugin {
                plugin: self.manifest.name.clone(),
                message: "Invalid guest pointer: string data out of bounds".to_string(),
            });
        }

        String::from_utf8(mem_data[str_start..str_end].to_vec()).map_err(|e| Error::Plugin {
            plugin: self.manifest.name.clone(),
            message: format!("Invalid UTF-8 from guest: {}", e),
        })
    }

    /// Call a guest function that takes (ptr, len) and returns a pointer to modified text.
    /// Returns `None` if the function returns 0 (no modification).
    fn call_filter(
        &self,
        store: &mut Store<()>,
        func: &TypedFunc<(i32, i32), i32>,
        json_input: &str,
    ) -> Option<String> {
        let data = json_input.as_bytes();
        let ptr = match self.write_to_guest(store, data) {
            Ok(p) => p,
            Err(e) => {
                error!("WASM plugin '{}': {}", self.manifest.name, e);
                return None;
            }
        };

        match func.call(&mut *store, (ptr, data.len() as i32)) {
            Ok(result_ptr) => {
                if result_ptr == 0 {
                    None
                } else {
                    match self.read_string_from_guest(store, result_ptr) {
                        Ok(s) => Some(s),
                        Err(e) => {
                            error!("WASM plugin '{}': {}", self.manifest.name, e);
                            None
                        }
                    }
                }
            }
            Err(e) => {
                error!(
                    "WASM plugin '{}' function call failed: {}",
                    self.manifest.name, e
                );
                None
            }
        }
    }
}

impl Plugin for WasmPlugin {
    fn manifest(&self) -> &PluginManifest {
        &self.manifest
    }

    fn on_translation(&self, translation: &Translation) -> Option<String> {
        let func = self.fn_on_translation.as_ref()?;
        let json = serde_json::to_string(translation).ok()?;
        let mut store = self.store.lock().ok()?;
        self.call_filter(&mut store, func, &json)
    }

    fn on_transcription(&self, transcription: &Transcription) -> Option<String> {
        let func = self.fn_on_transcription.as_ref()?;
        let json = serde_json::to_string(transcription).ok()?;
        let mut store = self.store.lock().ok()?;
        self.call_filter(&mut store, func, &json)
    }

    fn on_event(&self, event: &PipelineEvent) {
        let func = match self.fn_on_event.as_ref() {
            Some(f) => f,
            None => return,
        };
        let json = match serde_json::to_string(&event) {
            Ok(j) => j,
            Err(_) => return,
        };
        let mut store = match self.store.lock() {
            Ok(s) => s,
            Err(_) => return,
        };
        let data = json.as_bytes();
        let ptr = match self.write_to_guest(&mut store, data) {
            Ok(p) => p,
            Err(e) => {
                error!("WASM plugin '{}': {}", self.manifest.name, e);
                return;
            }
        };
        if let Err(e) = func.call(&mut *store, (ptr, data.len() as i32)) {
            error!(
                "WASM plugin '{}' on_event failed: {}",
                self.manifest.name, e
            );
        }
    }
}

/// Loader for WASM plugins
pub struct WasmPluginLoader {
    engine: Engine,
}

impl WasmPluginLoader {
    /// Create a new WASM plugin loader
    pub fn new() -> Result<Self, Error> {
        let engine = Engine::default();
        Ok(Self { engine })
    }

    /// Load a WASM plugin from a file path
    pub fn load(&self, wasm_path: &Path) -> Result<WasmPlugin, Error> {
        let wasm_bytes = std::fs::read(wasm_path).map_err(|e| Error::Plugin {
            plugin: wasm_path.display().to_string(),
            message: format!("Failed to read WASM file: {}", e),
        })?;
        self.load_bytes(&wasm_bytes, &wasm_path.display().to_string())
    }

    /// Load a WASM plugin from raw bytes
    pub fn load_bytes(&self, wasm_bytes: &[u8], name_hint: &str) -> Result<WasmPlugin, Error> {
        let module = Module::new(&self.engine, wasm_bytes).map_err(|e| Error::Plugin {
            plugin: name_hint.to_string(),
            message: format!("Failed to compile WASM module: {}", e),
        })?;

        let linker = Linker::new(&self.engine);
        let mut store = Store::new(&self.engine, ());

        let instance = linker
            .instantiate(&mut store, &module)
            .map_err(|e| Error::Plugin {
                plugin: name_hint.to_string(),
                message: format!("Failed to instantiate WASM module: {}", e),
            })?;

        // Required: alloc function
        let fn_alloc: TypedFunc<i32, i32> =
            instance
                .get_typed_func(&mut store, "alloc")
                .map_err(|e| Error::Plugin {
                    plugin: name_hint.to_string(),
                    message: format!("WASM module missing 'alloc' export: {}", e),
                })?;

        // Required: manifest function
        let fn_manifest: TypedFunc<(), i32> = instance
            .get_typed_func(&mut store, "manifest")
            .map_err(|e| Error::Plugin {
                plugin: name_hint.to_string(),
                message: format!("WASM module missing 'manifest' export: {}", e),
            })?;

        // Call manifest() to get plugin metadata
        let manifest_ptr = fn_manifest
            .call(&mut store, ())
            .map_err(|e| Error::Plugin {
                plugin: name_hint.to_string(),
                message: format!("Failed to call manifest(): {}", e),
            })?;

        // Build a temporary plugin to read the manifest string
        let memory = instance
            .get_memory(&mut store, "memory")
            .ok_or_else(|| Error::Plugin {
                plugin: name_hint.to_string(),
                message: "WASM module has no 'memory' export".to_string(),
            })?;

        let manifest = {
            let mem_data = memory.data(&store);
            let start = manifest_ptr as usize;
            if start + 4 > mem_data.len() {
                return Err(Error::Plugin {
                    plugin: name_hint.to_string(),
                    message: "Manifest pointer out of bounds".to_string(),
                });
            }
            let len = u32::from_le_bytes(mem_data[start..start + 4].try_into().unwrap()) as usize;
            let str_start = start + 4;
            let str_end = str_start + len;
            if str_end > mem_data.len() {
                return Err(Error::Plugin {
                    plugin: name_hint.to_string(),
                    message: "Manifest string out of bounds".to_string(),
                });
            }
            let json_str =
                String::from_utf8(mem_data[str_start..str_end].to_vec()).map_err(|_| {
                    Error::Plugin {
                        plugin: name_hint.to_string(),
                        message: "Invalid UTF-8 in manifest".to_string(),
                    }
                })?;

            parse_wasm_manifest(&json_str).map_err(|e| Error::Plugin {
                plugin: name_hint.to_string(),
                message: format!("Failed to parse manifest JSON: {}", e),
            })?
        };

        debug!(
            "Loaded WASM plugin: {} v{}",
            manifest.name, manifest.version
        );

        // Optional function handles
        let fn_on_translation = instance
            .get_typed_func::<(i32, i32), i32>(&mut store, "on_translation")
            .ok();
        let fn_on_transcription = instance
            .get_typed_func::<(i32, i32), i32>(&mut store, "on_transcription")
            .ok();
        let fn_on_event = instance
            .get_typed_func::<(i32, i32), ()>(&mut store, "on_event")
            .ok();

        if fn_on_translation.is_none() && fn_on_transcription.is_none() && fn_on_event.is_none() {
            warn!(
                "WASM plugin '{}' exports no hook functions — it will be a no-op",
                manifest.name
            );
        }

        Ok(WasmPlugin {
            manifest,
            store: Mutex::new(store),
            instance,
            fn_on_translation,
            fn_on_transcription,
            fn_on_event,
            fn_alloc,
        })
    }
}

/// Parse a JSON manifest string into a `PluginManifest`
fn parse_wasm_manifest(json: &str) -> Result<PluginManifest, String> {
    let value: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;

    let name = value["name"]
        .as_str()
        .ok_or("missing 'name' field")?
        .to_string();
    let version = value["version"].as_str().unwrap_or("0.1.0").to_string();

    let capabilities = if let Some(caps) = value["capabilities"].as_array() {
        caps.iter()
            .filter_map(|c| match c.as_str()? {
                "audio_filter" => Some(PluginCapability::AudioFilter),
                "transcription_filter" => Some(PluginCapability::TranscriptionFilter),
                "translation_hook" => Some(PluginCapability::TranslationHook),
                "event_listener" => Some(PluginCapability::EventListener),
                "export" => Some(PluginCapability::Export),
                _ => None,
            })
            .collect()
    } else {
        vec![]
    };

    Ok(PluginManifest {
        name,
        version,
        capabilities,
        is_wasm: true,
    })
}

/// Register a WASM plugin with the PluginManager
impl crate::plugin::PluginManager {
    /// Load and register a WASM plugin from a file path
    pub fn register_wasm(&mut self, path: &Path) -> Result<(), Error> {
        let loader = WasmPluginLoader::new()?;
        let plugin = loader.load(path)?;
        self.register(std::sync::Arc::new(plugin));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wasm_plugin_loader_creation() {
        let loader = WasmPluginLoader::new();
        assert!(loader.is_ok(), "Engine should initialize");
    }

    #[test]
    fn test_wasm_plugin_invalid_module() {
        let loader = WasmPluginLoader::new().unwrap();
        let result = loader.load_bytes(b"not valid wasm", "invalid");
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(
            err.contains("Failed to compile"),
            "Expected compile error, got: {}",
            err
        );
    }

    #[test]
    fn test_parse_wasm_manifest_valid() {
        let json = r#"{"name":"my-plugin","version":"1.2.0","capabilities":["translation_hook","event_listener"]}"#;
        let manifest = parse_wasm_manifest(json).unwrap();
        assert_eq!(manifest.name, "my-plugin");
        assert_eq!(manifest.version, "1.2.0");
        assert!(manifest.is_wasm);
        assert_eq!(manifest.capabilities.len(), 2);
        assert!(manifest
            .capabilities
            .contains(&PluginCapability::TranslationHook));
        assert!(manifest
            .capabilities
            .contains(&PluginCapability::EventListener));
    }

    #[test]
    fn test_parse_wasm_manifest_missing_name() {
        let json = r#"{"version":"1.0"}"#;
        let result = parse_wasm_manifest(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_wasm_manifest_defaults() {
        let json = r#"{"name":"minimal"}"#;
        let manifest = parse_wasm_manifest(json).unwrap();
        assert_eq!(manifest.name, "minimal");
        assert_eq!(manifest.version, "0.1.0");
        assert!(manifest.capabilities.is_empty());
        assert!(manifest.is_wasm);
    }

    #[test]
    fn test_wasm_plugin_missing_file() {
        let loader = WasmPluginLoader::new().unwrap();
        let result = loader.load(Path::new("/nonexistent/plugin.wasm"));
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(
            err.contains("Failed to read"),
            "Expected file read error, got: {}",
            err
        );
    }

    /// Test with a minimal WAT (WebAssembly Text Format) module that provides
    /// the required exports. This verifies the full load path without needing
    /// a compiled Rust guest crate.
    #[test]
    fn test_wasm_plugin_load_minimal_wat() {
        // A minimal WAT module that exports: memory, alloc, manifest
        // The manifest function returns a pointer to a length-prefixed JSON string
        // that we pre-populate in the data section.
        let manifest_json = r#"{"name":"wat-test","version":"0.1.0","capabilities":[]}"#;
        let manifest_bytes = manifest_json.as_bytes();
        let manifest_len = manifest_bytes.len();

        // Build the data section: 4-byte LE length prefix + JSON bytes
        let mut data_section_content = (manifest_len as u32).to_le_bytes().to_vec();
        data_section_content.extend_from_slice(manifest_bytes);

        // We'll place the manifest at offset 0 in memory.
        // The alloc function is a simple bump allocator starting after our data.
        let alloc_start = data_section_content.len() as i32;

        // Build WAT
        let wat = format!(
            r#"(module
  (memory (export "memory") 1)
  (data (i32.const 0) "{data_escaped}")
  (global $bump (mut i32) (i32.const {alloc_start}))
  (func (export "manifest") (result i32)
    i32.const 0
  )
  (func (export "alloc") (param $size i32) (result i32)
    (local $ptr i32)
    global.get $bump
    local.set $ptr
    global.get $bump
    local.get $size
    i32.add
    global.set $bump
    local.get $ptr
  )
  (func (export "dealloc") (param $ptr i32) (param $len i32)
    ;; no-op bump allocator
  )
)"#,
            data_escaped = escape_wat_data(&data_section_content),
            alloc_start = alloc_start,
        );

        let wasm_bytes = wat::parse_str(&wat).expect("WAT should parse");
        let loader = WasmPluginLoader::new().unwrap();
        let plugin = loader.load_bytes(&wasm_bytes, "wat-test");

        match plugin {
            Ok(p) => {
                assert_eq!(p.manifest.name, "wat-test");
                assert_eq!(p.manifest.version, "0.1.0");
                assert!(p.manifest.is_wasm);
                assert!(p.fn_on_translation.is_none());
                assert!(p.fn_on_transcription.is_none());
                assert!(p.fn_on_event.is_none());
            }
            Err(e) => panic!("Failed to load WAT module: {}", e),
        }
    }

    /// Escape bytes for WAT data section string literal
    fn escape_wat_data(bytes: &[u8]) -> String {
        bytes
            .iter()
            .map(|b| format!("\\{:02x}", b))
            .collect::<String>()
    }
}
