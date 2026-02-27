//! SRT and WebVTT subtitle export plugin

use crate::plugin::{Plugin, PluginCapability, PluginManifest};
use bbb_translate::Translation;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use tracing::{debug, error};

/// Subtitle format for export
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtitleFormat {
    Srt,
    WebVtt,
}

/// Plugin that exports translations to SRT or WebVTT files
pub struct SubtitleExporter {
    manifest: PluginManifest,
    format: SubtitleFormat,
    output_path: PathBuf,
    state: Mutex<ExporterState>,
}

struct ExporterState {
    /// Current subtitle index (1-based for SRT)
    index: u32,
    /// Timestamp tracking — elapsed milliseconds
    elapsed_ms: u64,
    /// Whether the header has been written (for WebVTT)
    header_written: bool,
}

impl SubtitleExporter {
    /// Create a new subtitle exporter
    pub fn new(format: SubtitleFormat, output_path: PathBuf) -> Self {
        let format_name = match format {
            SubtitleFormat::Srt => "srt",
            SubtitleFormat::WebVtt => "webvtt",
        };

        Self {
            manifest: PluginManifest {
                name: format!("{}-export", format_name).to_string(),
                version: "1.0.0".to_string(),
                capabilities: vec![PluginCapability::Export],
                is_wasm: false,
            },
            format,
            output_path,
            state: Mutex::new(ExporterState {
                index: 0,
                elapsed_ms: 0,
                header_written: false,
            }),
        }
    }

    /// Format timestamp for SRT: HH:MM:SS,mmm
    fn format_srt_timestamp(ms: u64) -> String {
        let hours = ms / 3_600_000;
        let minutes = (ms % 3_600_000) / 60_000;
        let seconds = (ms % 60_000) / 1_000;
        let millis = ms % 1_000;
        format!("{:02}:{:02}:{:02},{:03}", hours, minutes, seconds, millis)
    }

    /// Format timestamp for WebVTT: HH:MM:SS.mmm
    fn format_webvtt_timestamp(ms: u64) -> String {
        let hours = ms / 3_600_000;
        let minutes = (ms % 3_600_000) / 60_000;
        let seconds = (ms % 60_000) / 1_000;
        let millis = ms % 1_000;
        format!("{:02}:{:02}:{:02}.{:03}", hours, minutes, seconds, millis)
    }

    fn write_entry(&self, text: &str, duration_ms: u64) {
        let mut state = match self.state.lock() {
            Ok(s) => s,
            Err(e) => {
                error!("Failed to lock exporter state: {}", e);
                return;
            }
        };

        let mut file = match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.output_path)
        {
            Ok(f) => f,
            Err(e) => {
                error!("Failed to open subtitle file {:?}: {}", self.output_path, e);
                return;
            }
        };

        // Write WebVTT header if needed
        if self.format == SubtitleFormat::WebVtt && !state.header_written {
            if let Err(e) = writeln!(file, "WEBVTT\n") {
                error!("Failed to write WebVTT header: {}", e);
                return;
            }
            state.header_written = true;
        }

        state.index += 1;
        let start_ms = state.elapsed_ms;
        let display_duration = if duration_ms > 0 { duration_ms } else { 3000 };
        let end_ms = start_ms + display_duration;
        state.elapsed_ms = end_ms;

        let entry = match self.format {
            SubtitleFormat::Srt => {
                format!(
                    "{}\n{} --> {}\n{}\n\n",
                    state.index,
                    Self::format_srt_timestamp(start_ms),
                    Self::format_srt_timestamp(end_ms),
                    text
                )
            }
            SubtitleFormat::WebVtt => {
                format!(
                    "{} --> {}\n{}\n\n",
                    Self::format_webvtt_timestamp(start_ms),
                    Self::format_webvtt_timestamp(end_ms),
                    text
                )
            }
        };

        if let Err(e) = file.write_all(entry.as_bytes()) {
            error!("Failed to write subtitle entry: {}", e);
        } else {
            debug!(
                "Exported subtitle #{} to {:?}",
                state.index, self.output_path
            );
        }
    }
}

impl Plugin for SubtitleExporter {
    fn manifest(&self) -> &PluginManifest {
        &self.manifest
    }

    fn on_pipeline_start(&self) {
        // Reset state and clear the file
        if let Ok(mut state) = self.state.lock() {
            state.index = 0;
            state.elapsed_ms = 0;
            state.header_written = false;
        }
        // Truncate the output file
        if let Err(e) = std::fs::write(&self.output_path, "") {
            error!("Failed to initialize subtitle file: {}", e);
        }
    }

    fn on_translation(&self, translation: &Translation) -> Option<String> {
        self.write_entry(&translation.text, 3000);
        None // Don't modify the translation text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_srt_timestamp_format() {
        assert_eq!(SubtitleExporter::format_srt_timestamp(0), "00:00:00,000");
        assert_eq!(
            SubtitleExporter::format_srt_timestamp(3_723_456),
            "01:02:03,456"
        );
        assert_eq!(
            SubtitleExporter::format_srt_timestamp(90_000),
            "00:01:30,000"
        );
    }

    #[test]
    fn test_webvtt_timestamp_format() {
        assert_eq!(SubtitleExporter::format_webvtt_timestamp(0), "00:00:00.000");
        assert_eq!(
            SubtitleExporter::format_webvtt_timestamp(3_723_456),
            "01:02:03.456"
        );
    }

    #[test]
    fn test_srt_export_to_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.srt");

        let exporter = SubtitleExporter::new(SubtitleFormat::Srt, path.clone());
        exporter.on_pipeline_start();

        let t1 = Translation {
            text: "Hello world".to_string(),
            source_language: bbb_types::Language::En,
            target_language: bbb_types::Language::Es,
            confidence: 0.9,
            alternatives: vec![],
        };
        exporter.on_translation(&t1);

        let t2 = Translation {
            text: "Second line".to_string(),
            source_language: bbb_types::Language::En,
            target_language: bbb_types::Language::Es,
            confidence: 0.85,
            alternatives: vec![],
        };
        exporter.on_translation(&t2);

        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("1\n00:00:00,000 --> 00:00:03,000\nHello world"));
        assert!(content.contains("2\n00:00:03,000 --> 00:00:06,000\nSecond line"));
    }

    #[test]
    fn test_webvtt_export_to_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.vtt");

        let exporter = SubtitleExporter::new(SubtitleFormat::WebVtt, path.clone());
        exporter.on_pipeline_start();

        let t = Translation {
            text: "Hello world".to_string(),
            source_language: bbb_types::Language::En,
            target_language: bbb_types::Language::Es,
            confidence: 0.9,
            alternatives: vec![],
        };
        exporter.on_translation(&t);

        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.starts_with("WEBVTT"));
        assert!(content.contains("00:00:00.000 --> 00:00:03.000\nHello world"));
    }

    #[test]
    fn test_export_appends() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("append.srt");

        let exporter = SubtitleExporter::new(SubtitleFormat::Srt, path.clone());
        exporter.on_pipeline_start();

        for i in 0..3 {
            let t = Translation {
                text: format!("Line {}", i + 1),
                source_language: bbb_types::Language::En,
                target_language: bbb_types::Language::Es,
                confidence: 0.9,
                alternatives: vec![],
            };
            exporter.on_translation(&t);
        }

        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("Line 1"));
        assert!(content.contains("Line 2"));
        assert!(content.contains("Line 3"));
        // Should have 3 entries
        let count = content.matches(" --> ").count();
        assert_eq!(count, 3);
    }
}
