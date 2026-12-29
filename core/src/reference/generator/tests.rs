use super::{argb_at, cache_name};
use crate::model::{Generator, GeneratorPattern};

const FULL_WIDTH: i32 = 1920;
const FULL_HEIGHT: i32 = 1080;
const TOP_ROW_Y: i32 = 315;
const CHROMA_ROW_Y: i32 = 675;
const RAMP_ROW_Y: i32 = 765;
const PLUGE_ROW_Y: i32 = 945;

fn ycc(argb: u32) -> (i32, i32, i32) {
    let red = f64::from((argb >> 16) & 0xFF) / 255.0;
    let green = f64::from((argb >> 8) & 0xFF) / 255.0;
    let blue = f64::from(argb & 0xFF) / 255.0;
    let luma = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
    let y = (16.0 + 219.0 * luma).round() as i32;
    let cb = (128.0 + 224.0 * (blue - luma) / 1.8556).round() as i32;
    let cr = (128.0 + 224.0 * (red - luma) / 1.5748).round() as i32;
    (y, cb, cr)
}

fn sample(pattern: GeneratorPattern, x: i32, y: i32) -> u32 {
    sized(pattern, x, y, FULL_WIDTH, FULL_HEIGHT)
}

fn sized(pattern: GeneratorPattern, x: i32, y: i32, width: i32, height: i32) -> u32 {
    let generator = Generator {
        pattern,
        ..Generator::default()
    };
    argb_at(&generator, x, y, width, height)
}

#[test]
fn colour_bars_top_row_matches_rp219_luma_and_chroma_at_bar_centres() {
    let centres = [100, 342, 548, 754, 959, 1165, 1371, 1577, 1820];
    let expected = [
        (104, 128, 128),
        (180, 128, 128),
        (168, 44, 136),
        (145, 147, 44),
        (133, 63, 52),
        (63, 193, 204),
        (51, 109, 212),
        (28, 212, 120),
        (104, 128, 128),
    ];
    for (x, want) in centres.into_iter().zip(expected) {
        assert_eq!(
            ycc(sample(GeneratorPattern::ColorBars75, x, TOP_ROW_Y)),
            want
        );
    }
}

#[test]
fn colour_bar_codes_are_full_range_rgb_at_the_reference_levels() {
    assert_eq!(
        sample(GeneratorPattern::ColorBars75, 342, TOP_ROW_Y),
        0xFFBF_BFBF
    );
    assert_eq!(
        sample(GeneratorPattern::ColorBars75, 548, TOP_ROW_Y),
        0xFFBF_BF00
    );
    assert_eq!(
        sample(GeneratorPattern::ColorBars75, 100, TOP_ROW_Y),
        0xFF66_6666
    );
    assert_eq!(
        sample(GeneratorPattern::ColorBars100, 548, TOP_ROW_Y),
        0xFFFF_FF00
    );
    assert_eq!(
        sample(GeneratorPattern::ColorBars100, 960, CHROMA_ROW_Y),
        0xFFFF_FFFF
    );
}

#[test]
fn chroma_row_uses_full_saturation_sides_and_centre_white_at_the_bar_level() {
    let bars = GeneratorPattern::ColorBars75;
    assert_eq!(ycc(sample(bars, 100, CHROMA_ROW_Y)), (188, 154, 16));
    assert_eq!(ycc(sample(bars, 960, CHROMA_ROW_Y)), (180, 128, 128));
    assert_eq!(ycc(sample(bars, 1800, CHROMA_ROW_Y)), (32, 240, 118));
    let full = GeneratorPattern::ColorBars100;
    assert_eq!(ycc(sample(full, 960, CHROMA_ROW_Y)), (235, 128, 128));
}

#[test]
fn ramp_and_pluge_rows_match_the_reference_codes() {
    let bars = GeneratorPattern::ColorBars75;
    assert_eq!(ycc(sample(bars, 100, RAMP_ROW_Y)), (219, 16, 138));
    assert_eq!(sample(bars, 240, RAMP_ROW_Y), 0xFF00_0000);
    assert_eq!(sample(bars, 960, RAMP_ROW_Y), 0xFF80_8080);
    assert_eq!(sample(bars, 1679, RAMP_ROW_Y), 0xFFFF_FFFF);
    assert_eq!(ycc(sample(bars, 1820, RAMP_ROW_Y)), (63, 102, 240));
    assert_eq!(ycc(sample(bars, 100, PLUGE_ROW_Y)), (49, 128, 128));
    assert_eq!(ycc(sample(bars, 400, PLUGE_ROW_Y)), (16, 128, 128));
    assert_eq!(ycc(sample(bars, 700, PLUGE_ROW_Y)), (235, 128, 128));
    assert_eq!(ycc(sample(bars, 1300, PLUGE_ROW_Y)), (20, 128, 128));
    assert_eq!(ycc(sample(bars, 1440, PLUGE_ROW_Y)), (25, 128, 128));
}

#[test]
fn pluge_generator_uses_the_same_strip_at_every_height() {
    let pluge = GeneratorPattern::Pluge;
    assert_eq!(sample(pluge, 1300, 100), 0xFF05_0505);
    assert_eq!(sample(pluge, 1300, 100), sample(pluge, 1300, 1000));
}

#[test]
fn gray_ramp_covers_zero_to_full_across_any_width() {
    let ramp = GeneratorPattern::GrayRamp;
    assert_eq!(sized(ramp, 0, 0, 1000, FULL_HEIGHT), 0xFF00_0000);
    assert_eq!(sized(ramp, 500, 0, 1000, FULL_HEIGHT), 0xFF80_8080);
    assert_eq!(sized(ramp, 999, 0, 1000, FULL_HEIGHT), 0xFFFF_FFFF);
}

#[test]
fn portrait_raster_keeps_the_same_fractional_layout() {
    let bars = GeneratorPattern::ColorBars75;
    assert_eq!(sized(bars, 192, 500, 1080, 1920), 0xFFBF_BFBF);
    assert_eq!(sized(bars, 0, 500, 1080, 1920), 0xFF66_6666);
    assert_eq!(sized(bars, 0, 1900, 1080, 1920), 0xFF26_2626);
}

#[test]
fn solid_fill_ignores_alpha_and_keeps_the_colour() {
    let solid = Generator {
        pattern: GeneratorPattern::Solid,
        color_argb: 0x80FF_0000,
        ..Generator::default()
    };
    assert_eq!(argb_at(&solid, 0, 0, 16, 16), 0xFFFF_0000);
}

#[test]
fn cache_name_keeps_the_pattern_revision_and_size() {
    let solid = Generator {
        pattern: GeneratorPattern::Solid,
        color_argb: 0xFF00_00FF,
        ..Generator::default()
    };
    assert_eq!(
        cache_name(&solid, FULL_WIDTH, FULL_HEIGHT),
        "generator-v2-solid-ff0000ff-1920x1080",
    );
}
