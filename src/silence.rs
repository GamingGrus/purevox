/// Trim quiet edges and long silent gaps using windowed RMS detection.
pub fn trim_silence(
    input: &[f32],
    sample_rate: u32,
    threshold_db: f32,
    min_silence_ms: u32,
    pad_ms: u32,
) -> Vec<f32> {
    if input.is_empty() || sample_rate == 0 {
        return Vec::new();
    }
    let threshold = 10.0f32.powf(threshold_db / 20.0);
    let window = ((sample_rate as usize) / 100).max(1);
    let mut regions: Vec<(usize, usize)> = Vec::new();
    let mut active: Option<usize> = None;
    for start in (0..input.len()).step_by(window) {
        let end = (start + window).min(input.len());
        let rms =
            (input[start..end].iter().map(|x| x * x).sum::<f32>() / (end - start) as f32).sqrt();
        if rms >= threshold {
            if active.is_none() {
                active = Some(start);
            }
        } else if let Some(region_start) = active.take() {
            regions.push((region_start, start));
        }
    }
    if let Some(region_start) = active {
        regions.push((region_start, input.len()));
    }
    if regions.is_empty() {
        return Vec::new();
    }

    let min_gap = (sample_rate as u64 * min_silence_ms as u64 / 1000) as usize;
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (start, end) in regions {
        if let Some(last) = merged.last_mut() {
            if start.saturating_sub(last.1) < min_gap {
                last.1 = end;
                continue;
            }
        }
        merged.push((start, end));
    }
    let pad = (sample_rate as u64 * pad_ms as u64 / 1000) as usize;
    let mut padded: Vec<(usize, usize)> = Vec::new();
    for (start, end) in merged {
        let range = (
            start.saturating_sub(pad),
            end.saturating_add(pad).min(input.len()),
        );
        if let Some(last) = padded.last_mut() {
            if range.0 <= last.1 {
                last.1 = last.1.max(range.1);
                continue;
            }
        }
        padded.push(range);
    }
    let mut output = Vec::new();
    for (start, end) in padded {
        output.extend_from_slice(&input[start..end]);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_is_empty() {
        assert!(trim_silence(&[], 48_000, -38.0, 400, 120).is_empty());
    }
    #[test]
    fn silence_is_removed() {
        assert!(trim_silence(&vec![0.0; 4800], 48_000, -38.0, 400, 120).is_empty());
    }
    #[test]
    fn tiny_signal_does_not_panic() {
        assert!(trim_silence(&[0.0; 10], 48_000, -38.0, 400, 120).is_empty());
    }
    #[test]
    fn long_edges_trim_and_padding_kept() {
        let mut x = vec![0.0; 4800];
        x.extend(vec![0.5; 4800]);
        x.extend(vec![0.0; 4800]);
        let y = trim_silence(&x, 48_000, -38.0, 100, 20);
        assert_eq!(y.len(), 4800 + 1920);
        assert_eq!(y.first(), Some(&0.0));
        assert_eq!(y.last(), Some(&0.0));
        assert!(y[960..y.len() - 960].iter().any(|v| *v > 0.0));
    }
    #[test]
    fn short_internal_silence_preserved() {
        let mut x = vec![0.5; 4800];
        x.extend(vec![0.0; 480]);
        x.extend(vec![0.5; 4800]);
        let y = trim_silence(&x, 48_000, -38.0, 100, 0);
        assert_eq!(y.len(), x.len());
    }
}
