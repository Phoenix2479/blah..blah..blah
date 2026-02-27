use anyhow::{bail, Context, Result};
use bbb_audio::{AudioChunk, AudioSource, FileSource, MicrophoneSource};
use bbb_transcribe::{Transcriber, WhisperTranscriber};
use bbb_translate::Translator;
use bbb_types::Language;
use clap::{Parser, Subcommand, ValueEnum};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use tracing::{error, info};

#[derive(Parser)]
#[command(
    name = "bbb",
    about = "blah..blah..blah — Real-time voice translation CLI",
    version,
    after_help = "Examples:\n  \
        bbb translate --from auto --to es              # Mic -> Spanish (stdout)\n  \
        bbb translate --from en --to fr --input a.wav  # File -> French\n  \
        bbb transcribe --from auto                     # Mic -> text\n  \
        bbb models list                                # Show available models\n  \
        bbb models download whisper-base               # Download a model"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Log level (error, warn, info, debug, trace)
    #[arg(long, default_value = "warn", global = true)]
    log_level: String,

    /// Output format
    #[arg(long, default_value = "text", global = true)]
    format: OutputFormat,
}

#[derive(Subcommand)]
enum Commands {
    /// Transcribe audio to text
    Transcribe {
        /// Source language (or "auto" for detection)
        #[arg(long, default_value = "auto")]
        from: String,
        /// Input WAV file (omit for microphone)
        #[arg(long)]
        input: Option<PathBuf>,
        /// Whisper model to use
        #[arg(long, default_value = "base")]
        model: String,
    },
    /// Transcribe and translate audio
    Translate {
        /// Source language (or "auto")
        #[arg(long, default_value = "auto")]
        from: String,
        /// Target language
        #[arg(long)]
        to: String,
        /// Input WAV file (omit for microphone)
        #[arg(long)]
        input: Option<PathBuf>,
        /// Whisper model to use
        #[arg(long, default_value = "base")]
        model: String,
        /// Use cloud APIs (requires API keys in OS keychain)
        #[arg(long)]
        cloud: bool,
    },
    /// Manage AI models
    Models {
        #[command(subcommand)]
        action: ModelAction,
    },
    /// Show available languages
    Languages,
}

#[derive(Subcommand)]
enum ModelAction {
    /// List all available models
    List,
    /// Download a model by ID
    Download {
        /// Model ID (e.g. "whisper-base", "whisper-small-q8")
        model_id: String,
    },
    /// Show path to models directory
    Path,
}

#[derive(Clone, ValueEnum)]
enum OutputFormat {
    /// Plain text output
    Text,
    /// JSON output
    Json,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(&cli.log_level)),
        )
        .with_writer(std::io::stderr)
        .init();

    match cli.command {
        Commands::Transcribe { from, input, model } => {
            run_transcribe(&from, input.as_deref(), &model, &cli.format).await
        }
        Commands::Translate {
            from,
            to,
            input,
            model,
            cloud,
        } => run_translate(&from, &to, input.as_deref(), &model, cloud, &cli.format).await,
        Commands::Models { action } => run_models(action, &cli.format).await,
        Commands::Languages => run_languages(&cli.format),
    }
}

async fn run_transcribe(
    from: &str,
    input: Option<&std::path::Path>,
    model_name: &str,
    format: &OutputFormat,
) -> Result<()> {
    let transcriber = build_transcriber(model_name, from)?;

    let chunks = collect_audio(input).await?;
    for chunk in chunks {
        let result = transcriber
            .transcribe(&chunk)
            .await
            .context("Transcription failed")?;
        if result.text.trim().is_empty() {
            continue;
        }
        match format {
            OutputFormat::Text => {
                println!("{}", result.text.trim());
            }
            OutputFormat::Json => {
                println!(
                    "{}",
                    serde_json::to_string(&result).context("JSON serialization failed")?
                );
            }
        }
        std::io::stdout().flush().ok();
    }
    Ok(())
}

async fn run_translate(
    from: &str,
    to: &str,
    input: Option<&std::path::Path>,
    model_name: &str,
    cloud: bool,
    format: &OutputFormat,
) -> Result<()> {
    let source_lang = parse_language(from);
    let target_lang = parse_language(to);
    let transcriber = build_transcriber(model_name, from)?;
    let translator = build_translator(cloud, &target_lang).await?;

    let chunks = collect_audio(input).await?;
    for chunk in chunks {
        let transcription = transcriber
            .transcribe(&chunk)
            .await
            .context("Transcription failed")?;
        if transcription.text.trim().is_empty() {
            continue;
        }

        let src = if source_lang == Language::Auto {
            &transcription.language
        } else {
            &source_lang
        };

        let translation = translator
            .translate(&transcription.text, src, &target_lang)
            .await
            .context("Translation failed")?;

        match format {
            OutputFormat::Text => {
                println!("{}", translation.text.trim());
            }
            OutputFormat::Json => {
                let output = serde_json::json!({
                    "original": transcription.text.trim(),
                    "translated": translation.text.trim(),
                    "source_language": src.as_code(),
                    "target_language": target_lang.as_code(),
                    "confidence": translation.confidence,
                });
                println!("{}", serde_json::to_string(&output)?);
            }
        }
        std::io::stdout().flush().ok();
    }
    Ok(())
}

async fn run_models(action: ModelAction, format: &OutputFormat) -> Result<()> {
    let manager = bbb_models::ModelManager::new();

    match action {
        ModelAction::List => {
            let models = manager.list_models().await;
            match format {
                OutputFormat::Text => {
                    println!(
                        "{:<25} {:<30} {:<10} {:<6} DOWNLOADED",
                        "ID", "NAME", "SIZE", "QUANT"
                    );
                    println!("{}", "-".repeat(85));
                    for m in &models {
                        let size = format_bytes(m.size_bytes);
                        let downloaded = if m.local_path.is_some() { "yes" } else { "no" };
                        println!(
                            "{:<25} {:<30} {:<10} {:<6} {}",
                            m.id, m.name, size, m.quantization, downloaded
                        );
                    }
                }
                OutputFormat::Json => {
                    let json: Vec<serde_json::Value> = models
                        .iter()
                        .map(|m| {
                            serde_json::json!({
                                "id": m.id,
                                "name": m.name,
                                "type": format!("{:?}", m.model_type),
                                "size_bytes": m.size_bytes,
                                "quantization": format!("{}", m.quantization),
                                "downloaded": m.local_path.is_some(),
                            })
                        })
                        .collect();
                    println!("{}", serde_json::to_string_pretty(&json)?);
                }
            }
        }
        ModelAction::Download { model_id } => {
            let model = bbb_models::ModelRegistry::get_model(&model_id)
                .context(format!("Unknown model: {}", model_id))?;

            eprintln!(
                "Downloading {} ({})...",
                model.name,
                format_bytes(model.size_bytes)
            );

            let last_pct = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(0));
            let last_pct_clone = last_pct.clone();

            manager
                .download(&model_id, move |downloaded, total| {
                    if total > 0 {
                        let pct = ((downloaded as f64 / total as f64) * 100.0) as u8;
                        let prev = last_pct_clone.swap(pct, std::sync::atomic::Ordering::Relaxed);
                        if pct != prev && pct.is_multiple_of(10) {
                            eprint!("{}%...", pct);
                        }
                    }
                })
                .await
                .context("Download failed")?;

            eprintln!("\nDone.");
        }
        ModelAction::Path => {
            println!("{}", bbb_models::default_models_dir().display());
        }
    }
    Ok(())
}

fn run_languages(format: &OutputFormat) -> Result<()> {
    let languages = [
        ("auto", "Auto-detect"),
        ("en", "English"),
        ("es", "Spanish"),
        ("fr", "French"),
        ("de", "German"),
        ("it", "Italian"),
        ("pt", "Portuguese"),
        ("ru", "Russian"),
        ("zh", "Chinese"),
        ("ja", "Japanese"),
        ("ko", "Korean"),
        ("ar", "Arabic"),
        ("hi", "Hindi"),
        ("nl", "Dutch"),
        ("pl", "Polish"),
        ("tr", "Turkish"),
        ("vi", "Vietnamese"),
        ("th", "Thai"),
        ("id", "Indonesian"),
    ];
    match format {
        OutputFormat::Text => {
            println!("{:<8} LANGUAGE", "CODE");
            println!("{}", "-".repeat(30));
            for (code, name) in &languages {
                println!("{:<8} {}", code, name);
            }
        }
        OutputFormat::Json => {
            let json: Vec<serde_json::Value> = languages
                .iter()
                .map(|(code, name)| serde_json::json!({"code": code, "name": name}))
                .collect();
            println!("{}", serde_json::to_string_pretty(&json)?);
        }
    }
    Ok(())
}

fn build_transcriber(model_name: &str, lang: &str) -> Result<Arc<dyn Transcriber>> {
    let models_dir = bbb_models::default_models_dir();
    let model_file = format!("ggml-{}.bin", model_name);
    let model_path = models_dir.join(&model_file);

    if !model_path.exists() {
        bail!(
            "Model file not found: {}\nRun: bbb models download whisper-{}",
            model_path.display(),
            model_name
        );
    }

    let mut transcriber = WhisperTranscriber::new(model_path, PathBuf::from("whisper-cli"));
    if lang != "auto" {
        transcriber = transcriber.with_language(parse_language(lang));
    }
    Ok(Arc::new(transcriber))
}

async fn build_translator(cloud: bool, _target: &Language) -> Result<Arc<dyn Translator>> {
    if cloud {
        // Try OpenAI translator first, then DeepL
        use bbb_config::{ApiKeyStore, ApiKeyType};
        if let Ok(Some(key)) = ApiKeyStore::get(&ApiKeyType::DeepL) {
            info!("Using DeepL translator");
            return Ok(Arc::new(bbb_translate::DeepLTranslator::new(key)));
        }
        if let Ok(Some(key)) = ApiKeyStore::get(&ApiKeyType::OpenAI) {
            info!("Using OpenAI translator");
            return Ok(Arc::new(bbb_translate::OpenAiTranslator::new(key)));
        }
        bail!("Cloud translation requested but no API keys found. Set them with the desktop app or bbb-config.");
    }

    // Try local NLLB
    let nllb = bbb_translate::NllbTranslator::with_defaults();
    if nllb.is_ready().await {
        return Ok(Arc::new(nllb));
    }

    bail!(
        "No translator available. Either:\n  \
         - Download NLLB model: bbb models download nllb-200-distilled-600m\n  \
         - Use --cloud flag with API keys configured"
    );
}

async fn collect_audio(input: Option<&std::path::Path>) -> Result<Vec<AudioChunk>> {
    match input {
        Some(path) => {
            if !path.exists() {
                bail!("Input file not found: {}", path.display());
            }
            let source = FileSource::new(path.to_path_buf());
            source
                .initialize()
                .await
                .context("Failed to initialize file source")?;
            let chunk = source
                .capture()
                .await
                .context("Failed to read audio file")?;
            Ok(vec![chunk])
        }
        None => {
            eprintln!("Recording from microphone... Press Ctrl+C to stop.");
            let source = MicrophoneSource::new();
            source
                .initialize()
                .await
                .context("Failed to initialize microphone")?;

            let mut chunks = Vec::new();
            // Capture ~5 seconds of audio in chunks
            for _ in 0..50 {
                match tokio::time::timeout(std::time::Duration::from_millis(200), source.capture())
                    .await
                {
                    Ok(Ok(chunk)) => chunks.push(chunk),
                    Ok(Err(e)) => {
                        error!("Audio capture error: {}", e);
                        break;
                    }
                    Err(_) => continue,
                }
            }
            source.stop().await.ok();
            if chunks.is_empty() {
                bail!("No audio captured from microphone");
            }
            eprintln!("Processing {} chunks...", chunks.len());
            Ok(chunks)
        }
    }
}

fn parse_language(code: &str) -> Language {
    match code {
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

fn format_bytes(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.1} GB", bytes as f64 / 1_000_000_000.0)
    } else if bytes >= 1_000_000 {
        format!("{:.0} MB", bytes as f64 / 1_000_000.0)
    } else if bytes >= 1_000 {
        format!("{:.0} KB", bytes as f64 / 1_000.0)
    } else {
        format!("{} B", bytes)
    }
}
