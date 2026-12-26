use crate::export::route::{PLANAR, SEMIPLANAR};

const DEFAULT_FRAME_RATE: f64 = 30.0;
const BITS_PER_PIXEL_PER_FRAME: f64 = 0.07 * 2.0;

pub fn native_video(mime: &str) -> bool {
    matches!(mime, "video/avc" | "video/hevc")
}

pub fn frame_rate(measured: Option<f64>) -> f64 {
    measured
        .filter(|fps| fps.is_finite() && *fps > 0.0)
        .unwrap_or(DEFAULT_FRAME_RATE)
}

pub fn output_size(width: usize, height: usize, target_height: usize) -> (usize, usize) {
    if height == 0 || height <= target_height {
        return (even(width), even(height));
    }
    let scaled = (width as f64 * target_height as f64 / height as f64).round() as usize;
    (even(scaled), even(target_height))
}

pub fn bitrate(width: usize, height: usize, fps: f64, range: (i32, i32)) -> i32 {
    let suggested = (width as f64 * height as f64 * fps * BITS_PER_PIXEL_PER_FRAME) as i32;
    suggested.max(range.0).min(range.1)
}

pub fn input_format(formats: &[i32]) -> Option<i32> {
    [SEMIPLANAR, PLANAR]
        .into_iter()
        .find(|format| formats.contains(format))
}

pub fn segment_offsets(lengths: &[i64]) -> Vec<i64> {
    lengths
        .iter()
        .scan(0, |offset, &length| {
            let start = *offset;
            *offset += length;
            Some(start)
        })
        .collect()
}

fn even(value: usize) -> usize {
    (value & !1).max(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_media3_size_and_bitrate_rules() {
        assert_eq!(output_size(1920, 1080, 720), (1280, 720));
        assert_eq!(output_size(640, 360, 720), (640, 360));
        assert_eq!(output_size(1919, 1079, 720), (1280, 720));
        assert_eq!(frame_rate(None), 30.0);
        assert_eq!(bitrate(1280, 720, 30.0, (1, 100_000_000)), 3_870_720);
        assert_eq!(bitrate(1280, 720, 30.0, (1, 2_000_000)), 2_000_000);
        assert_eq!(segment_offsets(&[10, 10, 5]), vec![0, 10, 20]);
    }

    #[test]
    fn falls_back_when_no_native_path_fits() {
        assert!(native_video("video/avc"));
        assert!(!native_video("video/x-vnd.on2.vp9"));
        assert_eq!(input_format(&[1, PLANAR]), Some(PLANAR));
        assert_eq!(input_format(&[1]), None);
    }
}
