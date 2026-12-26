use framewell_core::compositor::Frame;
use framewell_core::render::scope::{analyze_bt2020_signal, analyze_rgba};

const RED_LUMA: usize = 54;
const GREEN_LUMA: usize = 182;

fn red_green_split() -> Vec<u8> {
    let mut rgba = Vec::with_capacity(4 * 4 * 2);
    for _row in 0..2 {
        for column in 0..4 {
            let pixel: [u8; 4] = if column < 2 {
                [255, 0, 0, 255]
            } else {
                [0, 255, 0, 255]
            };
            rgba.extend_from_slice(&pixel);
        }
    }
    rgba
}

#[test]
fn two_colour_split_and_flat_grey_land_in_known_bins() {
    let split = analyze_rgba(4, 2, &red_green_split()).expect("split frame matches its size");
    assert_eq!(split.histogram[RED_LUMA], 4);
    assert_eq!(split.histogram[GREEN_LUMA], 4);
    assert_eq!(split.histogram.iter().sum::<u32>(), 8);
    assert_eq!(split.waveform_at(0, RED_LUMA), 2);
    assert_eq!(split.waveform_at(64, RED_LUMA), 2);
    assert_eq!(split.waveform_at(128, GREEN_LUMA), 2);
    assert_eq!(split.waveform_at(192, GREEN_LUMA), 2);
    assert_eq!(split.vectorscope_at(98, 255), 4);
    assert_eq!(split.vectorscope_at(29, 12), 4);

    let grey = analyze_rgba(2, 2, &[128; 16]).expect("grey frame matches its size");
    assert_eq!(grey.histogram[128], 4);
    assert_eq!(grey.vectorscope_at(128, 128), 4);
}

#[test]
fn mismatched_buffers_and_empty_frames_produce_no_scopes() {
    let split = red_green_split();
    assert!(analyze_rgba(4, 2, &split[..31]).is_none());
    assert!(analyze_rgba(0, 2, &[]).is_none());
}

#[test]
fn hdr_scopes_bin_bt2020_luma_and_chroma_before_rgb_quantization() {
    let frame = Frame::from_fn(1, 1, |_, _| [175.0 / 1023.0, 0.0, 0.0, 1.0]);
    let scopes = analyze_bt2020_signal(&frame);

    assert_eq!(scopes.histogram[11], 1);
    assert_eq!(scopes.waveform_at(0, 11), 1);
    assert_eq!(scopes.vectorscope_at(121, 149), 1);
    assert_eq!(scopes.parade_at(0, 0, 44), 1);
}
