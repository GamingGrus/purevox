pub mod denoise;
pub mod io;
pub mod normalize;
pub mod silence;

use anyhow::{bail, Context, Result};
use std::path::Path;

#[derive(Clone, Debug)]
pub struct PipelineConfig {
    pub denoise: bool,
    pub trim: bool,
    pub normalize: bool,
    pub threshold_db: f32,
    pub min_silence_ms: u32,
    pub pad_ms: u32,
    pub target_db: f32,
}
impl Default for PipelineConfig {
    fn default() -> Self {
        Self {
            denoise: true,
            trim: true,
            normalize: true,
            threshold_db: -38.0,
            min_silence_ms: 400,
            pad_ms: 120,
            target_db: -1.5,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PipelineStats {
    pub sample_rate: u32,
    pub input_samples: usize,
    pub output_samples: usize,
    pub input_peak_dbfs: f32,
    pub output_peak_dbfs: f32,
}

pub fn process_audio(
    input_path: impl AsRef<Path>,
    output_path: impl AsRef<Path>,
    config: &PipelineConfig,
) -> Result<PipelineStats> {
    if !config.threshold_db.is_finite() || !config.target_db.is_finite() {
        bail!("threshold-db and target-db must be finite numbers");
    }
    if config.target_db > 0.0 {
        bail!("target-db must be at or below 0 dBFS");
    }
    let (sample_rate, mut audio) = io::read_wav(&input_path)?;
    let input_samples = audio.len();
    let input_peak_dbfs = normalize::peak_dbfs(&audio);
    if config.denoise {
        audio = denoise::denoise(&audio);
    }
    if config.trim {
        audio = silence::trim_silence(
            &audio,
            sample_rate,
            config.threshold_db,
            config.min_silence_ms,
            config.pad_ms,
        );
    }
    if config.normalize {
        audio = normalize::normalize_peak(&audio, config.target_db);
    }
    let output_samples = audio.len();
    let output_peak_dbfs = normalize::peak_dbfs(&audio);
    io::write_wav(&output_path, sample_rate, &audio).with_context(|| "writing processed output")?;
    Ok(PipelineStats {
        sample_rate,
        input_samples,
        output_samples,
        input_peak_dbfs,
        output_peak_dbfs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_pipeline() {
        let root = std::env::temp_dir().join(format!("purevox-test-{}", std::process::id()));
        let input = root.join("input.wav");
        let output = root.join("nested/output.wav");
        let sr = 48_000;
        let samples: Vec<f32> = (0..sr)
            .map(|i| {
                if (sr / 4..sr * 3 / 4).contains(&i) {
                    0.2 * (i as f32 * 0.05).sin()
                } else {
                    0.0
                }
            })
            .collect();
        io::write_wav(&input, sr, &samples).unwrap();
        let config = PipelineConfig {
            denoise: false,
            threshold_db: -40.0,
            min_silence_ms: 100,
            pad_ms: 20,
            target_db: -3.0,
            ..Default::default()
        };
        let stats = process_audio(&input, &output, &config).unwrap();
        let (out_sr, out) = io::read_wav(&output).unwrap();
        assert_eq!(out_sr, sr);
        assert!(stats.output_samples > 0);
        assert!(out.len() < samples.len());
        assert!((normalize::peak_dbfs(&out) - (-3.0)).abs() < 0.1);
        let _ = std::fs::remove_dir_all(root);
    }
}
