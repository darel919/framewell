use framewell_core::render::{curve_texels, lut_texels, parse_cube};

const TWO_CUBED: &str = "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";

#[test]
fn curve_texels_store_half_float_entries_and_clamp_out_of_range_values() {
    let texels = curve_texels(&[0.0, 0.5, 2.0, f32::NAN]);
    assert_eq!((texels.width, texels.height), (4, 1));
    assert_eq!(
        texels.rgba16f,
        [
            0, 0, 0, 0, 0, 0, 0, 0x3c, 0, 0x38, 0, 0x38, 0, 0x38, 0, 0x3c, 0, 0x3c, 0, 0x3c, 0,
            0x3c, 0, 0x3c, 0, 0, 0, 0, 0, 0, 0, 0x3c,
        ]
    );
    assert_eq!(
        texels.rgba8,
        [
            0, 0, 0, 255, 128, 128, 128, 255, 255, 255, 255, 255, 0, 0, 0, 255
        ]
    );
}

#[test]
fn lut_atlas_stores_red_fastest_with_blue_tiles_side_by_side() {
    let lut = parse_cube(TWO_CUBED).expect("cube parses");
    let texels = lut_texels(&lut);
    assert_eq!((texels.width, texels.height), (4, 2));
    assert_eq!(
        texels.rgba8,
        [
            0, 0, 0, 255, 255, 0, 0, 255, 0, 0, 255, 255, 255, 0, 255, 255, 0, 255, 0, 255, 255,
            255, 0, 255, 0, 255, 255, 255, 255, 255, 255, 255,
        ]
    );
}
