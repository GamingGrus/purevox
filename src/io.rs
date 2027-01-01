use anyhow::{bail, Context, Result};
use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use std::path::Path;

/// Read supported PCM WAV data and downmix channels to mono floating-point samples.
pub fn read_wav(path: impl AsRef<Path>) -> Result<(u32, Vec<f32>)> {
    let path = path.as_ref();
    let mut reader =
        WavReader::open(path).with_context(|| format!("opening input WAV {}", path.display()))?;
    let spec = reader.spec();
    if spec.channels == 0 {
        bail!("input WAV has zero channels");
    }
    let channels = usize::from(spec.channels);
    let samples_result: Result<Vec<f32>> = match (spec.sample_format, spec.bits_per_sample) {
        (SampleFormat::Int, 16) => reader.samples::<i16>().map(|s| s.map(|v| v as f32 / 32768.0)).collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into),
        (SampleFormat::Int, 24) => reader.samples::<i32>().map(|s| s.map(|v| v as f32 / 8_388_608.0)).collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into),
        (SampleFormat::Int, 32) => reader.samples::<i32>().map(|s| s.map(|v| v as f32 / 2_147_483_648.0)).collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into),
        (SampleFormat::Float, 32) => reader.samples::<f32>().map(|s| s.map(|v| if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 })).collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into),
        (format, bits) => bail!("unsupported WAV encoding: {bits}-bit {format:?}; expected 16/24/32-bit PCM or 32-bit float"),
    };
    let samples =
        samples_result.with_context(|| format!("reading samples from {}", path.display()))?;
    let frames = samples.chunks_exact(channels);
    let mono = frames
        .map(|frame| (frame.iter().copied().sum::<f32>() / channels as f32).clamp(-1.0, 1.0))
        .collect();
    Ok((spec.sample_rate, mono))
}

/// Write mono samples as 16-bit PCM, creating parent directories when needed.
pub fn write_wav(path: impl AsRef<Path>, sample_rate: u32, samples: &[f32]) -> Result<()> {
    let path = path.as_ref();
    if sample_rate == 0 {
        bail!("sample rate must be greater than zero");
    }
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("creating output directory {}", parent.display()))?;
    }
    let spec = WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };
    let mut writer = WavWriter::create(path, spec)
        .with_context(|| format!("creating output WAV {}", path.display()))?;
    for &sample in samples {
        let value = if sample.is_finite() {
            sample.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let pcm = if value <= -1.0 {
            i16::MIN
        } else {
            (value * 32767.0).round() as i16
        };
        writer
            .write_sample(pcm)
            .with_context(|| format!("writing output WAV {}", path.display()))?;
    }
    writer
        .finalize()
        .with_context(|| format!("finalizing output WAV {}", path.display()))?;
    Ok(())
}
