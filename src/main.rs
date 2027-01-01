use anyhow::{bail, Result};
use clap::Parser;
use purevox::{process_audio, PipelineConfig};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "purevox",
    version,
    about = "Offline-first voiceover audio cleanup"
)]
struct Args {
    input: PathBuf,
    output: PathBuf,
    #[arg(long)]
    no_denoise: bool,
    #[arg(long, default_value_t = -38.0)]
    threshold_db: f32,
    #[arg(long, default_value_t = 400)]
    min_silence_ms: u32,
    #[arg(long, default_value_t = 120)]
    pad_ms: u32,
    #[arg(long, default_value_t = -1.5)]
    target_db: f32,
    #[arg(long)]
    no_trim: bool,
    #[arg(long)]
    no_normalize: bool,
    #[arg(long)]
    overwrite: bool,
}
fn run() -> Result<()> {
    let args = Args::parse();
    if !args.threshold_db.is_finite() || !args.target_db.is_finite() {
        bail!("--threshold-db and --target-db must be finite");
    }
    if args.target_db > 0.0 {
        bail!("--target-db must be at or below 0 dBFS");
    }
    if args.output.exists() && !args.overwrite {
        bail!(
            "output already exists: {} (pass --overwrite to replace it)",
            args.output.display()
        );
    }
    let config = PipelineConfig {
        denoise: !args.no_denoise,
        trim: !args.no_trim,
        normalize: !args.no_normalize,
        threshold_db: args.threshold_db,
        min_silence_ms: args.min_silence_ms,
        pad_ms: args.pad_ms,
        target_db: args.target_db,
    };
    let stats = process_audio(&args.input, &args.output, &config)?;
    if config.denoise && stats.sample_rate != 48_000 {
        eprintln!(
            "Warning: RNNoise is optimized for 48000 Hz; input is {} Hz.",
            stats.sample_rate
        );
    }
    let input_duration = stats.input_samples as f64 / stats.sample_rate as f64;
    let output_duration = stats.output_samples as f64 / stats.sample_rate as f64;
    let trimmed = (input_duration - output_duration).max(0.0);
    let pct = if input_duration > 0.0 {
        trimmed / input_duration * 100.0
    } else {
        0.0
    };
    println!("Processed successfully\nSample rate: {} Hz\nInput duration: {:.2} s\nOutput duration: {:.2} s\nTrimmed: {:.2} s ({:.1}%)\nPeak: {} -> {} dBFS\nOutput: {}", stats.sample_rate, input_duration, output_duration, trimmed, pct, format_peak(stats.input_peak_dbfs), format_peak(stats.output_peak_dbfs), args.output.display());
    Ok(())
}
fn format_peak(peak: f32) -> String {
    if peak.is_finite() {
        format!("{peak:.1}")
    } else {
        "-inf".to_string()
    }
}
fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error:#}");
        std::process::exit(1);
    }
}
