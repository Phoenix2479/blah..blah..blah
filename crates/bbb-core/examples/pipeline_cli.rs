//! CLI test harness for the translation pipeline.
//!
//! First proof that the pipeline works end-to-end.

// Arc is used with !Send types because the pipeline uses spawn_local, not spawn.
#![allow(clippy::arc_with_non_send_sync)]
//!
//! Usage:
//!   cargo run --example pipeline_cli -- --source-lang en --target-lang es
//!   cargo run --example pipeline_cli -- --cloud --target-lang fr
//!   cargo run --example pipeline_cli -- --help

use bbb_audio::MicrophoneSource;
use bbb_core::pipeline::PipelineEvent;
use bbb_core::{Language, OutputMode, PipelineBuilder};
use bbb_transcribe::{StubTranscriber, WhisperTranscriber};
use bbb_translate::{NllbTranslator, StubTranslator};
use std::path::PathBuf;
use std::sync::Arc;

fn parse_language(s: &str) -> Language {
    match s.to_lowercase().as_str() {
        "auto" => Language::Auto,
        "en" => Language::En,
        "es" => Language::Es,
        "fr" => Language::Fr,
        "de" => Language::De,
        "it" => Language::It,
        "pt" => Language::Pt,
        "ru" => Language::Ru,
        "zh" => Language::Zh,
        "ja" => Language::Ja,
        "ko" => Language::Ko,
        "ar" => Language::Ar,
        "hi" => Language::Hi,
        "nl" => Language::Nl,
        "pl" => Language::Pl,
        "tr" => Language::Tr,
        "vi" => Language::Vi,
        "th" => Language::Th,
        "id" => Language::Id,
        other => Language::Other(other.to_string()),
    }
}

struct CliArgs {
    source_lang: Language,
    target_lang: Language,
    cloud: bool,
    model_path: Option<PathBuf>,
}

fn parse_args() -> CliArgs {
    let args: Vec<String> = std::env::args().collect();
    let mut cli = CliArgs {
        source_lang: Language::Auto,
        target_lang: Language::Es,
        cloud: false,
        model_path: None,
    };

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--source-lang" | "-s" => {
                i += 1;
                if i < args.len() {
                    cli.source_lang = parse_language(&args[i]);
                }
            }
            "--target-lang" | "-t" => {
                i += 1;
                if i < args.len() {
                    cli.target_lang = parse_language(&args[i]);
                }
            }
            "--cloud" | "-c" => {
                cli.cloud = true;
            }
            "--model-path" | "-m" => {
                i += 1;
                if i < args.len() {
                    cli.model_path = Some(PathBuf::from(&args[i]));
                }
            }
            "--help" | "-h" => {
                eprintln!("pipeline_cli — end-to-end translation pipeline test");
                eprintln!();
                eprintln!("Usage:");
                eprintln!("  pipeline_cli [OPTIONS]");
                eprintln!();
                eprintln!("Options:");
                eprintln!("  -s, --source-lang LANG   Source language (default: auto)");
                eprintln!("  -t, --target-lang LANG   Target language (default: es)");
                eprintln!("  -c, --cloud              Use cloud APIs (requires API keys)");
                eprintln!("  -m, --model-path PATH    Path to Whisper model file");
                eprintln!("  -h, --help               Show this help");
                eprintln!();
                eprintln!("Languages: auto, en, es, fr, de, it, pt, ru, zh, ja, ko, ar, hi, ...");
                std::process::exit(0);
            }
            _ => {
                eprintln!("Unknown argument: {}", args[i]);
                std::process::exit(1);
            }
        }
        i += 1;
    }

    cli
}

#[tokio::main]
async fn main() {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cli = parse_args();

    eprintln!("=== blah..blah..blah Pipeline CLI ===");
    eprintln!(
        "Source: {} | Target: {} | Mode: {}",
        cli.source_lang.display_name(),
        cli.target_lang.display_name(),
        if cli.cloud { "cloud" } else { "local" }
    );
    eprintln!();

    // Build audio source
    let audio_source = Arc::new(MicrophoneSource::new());

    // Build transcriber
    let transcriber: Arc<dyn bbb_transcribe::Transcriber> = if cli.cloud {
        // Cloud mode: try OpenAI Whisper API key from environment
        match std::env::var("OPENAI_API_KEY") {
            Ok(key) if !key.is_empty() => {
                eprintln!("[transcriber] Using OpenAI Whisper API");
                let mut t = bbb_transcribe::OpenAiTranscriber::new(key);
                if cli.source_lang != Language::Auto {
                    t = t.with_language(cli.source_lang.clone());
                }
                Arc::new(t)
            }
            _ => {
                eprintln!("[transcriber] OPENAI_API_KEY not set, falling back to local Whisper");
                make_local_transcriber(&cli)
            }
        }
    } else {
        make_local_transcriber(&cli)
    };

    // Build translator
    let translator: Arc<dyn bbb_translate::Translator> = if cli.cloud {
        // Try DeepL first, then OpenAI
        if let Ok(key) = std::env::var("DEEPL_API_KEY") {
            if !key.is_empty() {
                eprintln!("[translator] Using DeepL API");
                Arc::new(bbb_translate::DeepLTranslator::new(key))
            } else {
                make_cloud_or_local_translator()
            }
        } else {
            make_cloud_or_local_translator()
        }
    } else {
        make_local_translator()
    };

    // Build pipeline
    let pipeline = PipelineBuilder::new()
        .source_language(cli.source_lang)
        .target_language(cli.target_lang)
        .output_mode(OutputMode::Subtitles)
        .audio_source(audio_source)
        .transcriber(transcriber)
        .translator(translator)
        .build()
        .expect("Failed to build pipeline");

    let pipeline = Arc::new(pipeline);

    eprintln!();
    eprintln!("Listening... (Ctrl+C to stop)");
    eprintln!("---");

    // Run everything inside a LocalSet (required because AudioSource is not Send)
    let local = tokio::task::LocalSet::new();
    local
        .run_until(async {
            // Start event consumer (must be inside LocalSet for spawn_local)
            let pipeline_ref = pipeline.clone();
            tokio::task::spawn_local(async move {
                let mut events = pipeline_ref.events().await;
                while let Some(event) = events.recv().await {
                    match event {
                        PipelineEvent::Translation(t) => {
                            println!("[{}] {}", t.source_language.as_code(), t.original_text);
                            println!("[{}] {}", t.target_language.as_code(), t.translated_text);
                            println!(
                                "    ({:.0}ms audio, {:.0}ms processing, {:.0}% confidence)",
                                t.audio_duration_ms,
                                t.processing_time_ms,
                                t.confidence * 100.0
                            );
                            println!();
                        }
                        PipelineEvent::Transcription(t) => {
                            eprintln!("  [transcribed] {}", t.text);
                        }
                        PipelineEvent::LanguageDetected(lang) => {
                            eprintln!("  [detected language] {}", lang.display_name());
                        }
                        PipelineEvent::Error(e) => {
                            eprintln!("  [ERROR] {}", e);
                        }
                        PipelineEvent::Started => {
                            eprintln!("  [pipeline started]");
                        }
                        PipelineEvent::Stopped => {
                            eprintln!("  [pipeline stopped]");
                            break;
                        }
                        PipelineEvent::AudioOutput(audio) => {
                            eprintln!(
                                "  [TTS output] {}ms @ {}Hz",
                                audio.duration_ms, audio.sample_rate
                            );
                        }
                        PipelineEvent::PartialTranscription(t) => {
                            eprint!("\r  [partial] {}...", t.text);
                        }
                        PipelineEvent::SpeechStarted { timestamp_ms } => {
                            eprintln!("  [speech started at {}ms]", timestamp_ms);
                        }
                        PipelineEvent::SpeechEnded { timestamp_ms } => {
                            eprintln!("  [speech ended at {}ms]", timestamp_ms);
                        }
                    }
                }
            });

            pipeline.start().await.expect("Failed to start pipeline");

            // Wait for Ctrl+C
            tokio::signal::ctrl_c()
                .await
                .expect("Failed to listen for Ctrl+C");

            eprintln!("\nStopping...");
            pipeline.stop().await.expect("Failed to stop pipeline");
        })
        .await;
}

fn make_local_transcriber(cli: &CliArgs) -> Arc<dyn bbb_transcribe::Transcriber> {
    let transcriber = if let Some(ref model_path) = cli.model_path {
        WhisperTranscriber::new(model_path.clone(), PathBuf::from("whisper-cli"))
    } else {
        WhisperTranscriber::with_defaults()
    };

    if transcriber.model_exists() {
        eprintln!("[transcriber] Using local Whisper");
        let t = if cli.source_lang != Language::Auto {
            transcriber.with_language(cli.source_lang.clone())
        } else {
            transcriber
        };
        Arc::new(t)
    } else {
        eprintln!("[transcriber] WARNING: No Whisper model found, using stub");
        eprintln!("             Download a model: see README or use --model-path");
        Arc::new(StubTranscriber::new(
            "Hello world (stub transcriber - no model loaded)".to_string(),
            Language::En,
        ))
    }
}

fn make_local_translator() -> Arc<dyn bbb_translate::Translator> {
    let translator = NllbTranslator::with_defaults();
    if translator.model_exists() {
        eprintln!("[translator] Using local NLLB");
        Arc::new(translator)
    } else {
        eprintln!("[translator] WARNING: No NLLB model found, using stub");
        Arc::new(StubTranslator::new("Stub", "[stub translation]"))
    }
}

fn make_cloud_or_local_translator() -> Arc<dyn bbb_translate::Translator> {
    if let Ok(key) = std::env::var("OPENAI_API_KEY") {
        if !key.is_empty() {
            eprintln!("[translator] Using OpenAI GPT translation");
            return Arc::new(bbb_translate::OpenAiTranslator::new(key));
        }
    }
    eprintln!("[translator] No cloud API keys found, falling back to local");
    make_local_translator()
}
