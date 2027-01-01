/// Scale a signal's peak to the requested dBFS target.
pub fn normalize_peak(input: &[f32], target_db: f32) -> Vec<f32> {
    if input.is_empty() {
        return Vec::new();
    }
    let peak = input.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
    if peak < 1e-6 {
        return input.iter().map(|s| s.clamp(-1.0, 1.0)).collect();
    }
    let target = 10.0f32.powf(target_db / 20.0).clamp(0.0, 1.0);
    let gain = target / peak;
    input.iter().map(|s| (s * gain).clamp(-1.0, 1.0)).collect()
}

pub fn peak_dbfs(input: &[f32]) -> f32 {
    let peak = input.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
    if peak <= 0.0 {
        f32::NEG_INFINITY
    } else {
        20.0 * peak.log10()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_and_silent_are_safe() {
        assert!(normalize_peak(&[], -3.0).is_empty());
        assert_eq!(normalize_peak(&[0.0; 4], -3.0), vec![0.0; 4]);
    }
    #[test]
    fn reaches_requested_peak() {
        let y = normalize_peak(&[0.1, -0.05], -6.0);
        assert!((peak_dbfs(&y) + 6.0).abs() < 1e-5);
    }
    #[test]
    fn clamps_peak() {
        let y = normalize_peak(&[0.8, -0.4], 0.0);
        assert!(y.iter().all(|s| (-1.0..=1.0).contains(s)));
        assert_eq!(peak_dbfs(&y), 0.0);
    }
}
