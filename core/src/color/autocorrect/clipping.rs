use super::pixel;

const CLIP_LEVEL: u32 = 250;

pub fn fraction(frames: &[Vec<u32>]) -> f32 {
    let total: usize = frames.iter().map(Vec::len).sum();
    if total == 0 {
        return 0.0;
    }
    let clipped = frames
        .iter()
        .flatten()
        .filter(|&&pixel| is_clipped(pixel))
        .count();
    clipped as f32 / total as f32
}

fn is_clipped(pixel: u32) -> bool {
    pixel::channels(pixel)
        .into_iter()
        .any(|channel| channel >= CLIP_LEVEL)
}
