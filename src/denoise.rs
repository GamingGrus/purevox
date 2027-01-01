use nnnoiseless::DenoiseState;

/// Reduce noise with RNNoise. Inputs and outputs are normalized `f32` samples.
pub fn denoise(input: &[f32]) -> Vec<f32> {
    if input.is_empty() {
        return Vec::new();
    }
    let mut state = DenoiseState::new();
    let mut output = Vec::with_capacity(input.len());
    for frame in input.chunks(nnnoiseless::FRAME_SIZE) {
        let mut in_frame = [0.0f32; nnnoiseless::FRAME_SIZE];
        let mut out_frame = [0.0f32; nnnoiseless::FRAME_SIZE];
        for (dst, &src) in in_frame.iter_mut().zip(frame) {
            *dst = (src.clamp(-1.0, 1.0) * 32768.0).clamp(-32768.0, 32767.0);
        }
        state.process_frame(&mut out_frame, &in_frame);
        output.extend(
            out_frame[..frame.len()]
                .iter()
                .map(|&s| (s / 32768.0).clamp(-1.0, 1.0)),
        );
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_is_empty() {
        assert!(denoise(&[]).is_empty());
    }
    #[test]
    fn preserves_non_frame_length() {
        let input = vec![0.0; nnnoiseless::FRAME_SIZE + 17];
        assert_eq!(denoise(&input).len(), input.len());
    }
}
