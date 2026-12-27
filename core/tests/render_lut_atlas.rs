use framewell_core::render::{
    AtlasLayout, AtlasUnavailable, Lut3d, LutError, Tiling, parse_cube, parse_cube_with_domain,
    plan_atlas,
};

const TOLERANCE: f32 = 1e-5;

fn linear(rgb: [f32; 3]) -> [f32; 3] {
    [0.1 + 0.6 * rgb[0], 0.3 * rgb[1], 0.9 * rgb[2] + 0.05]
}

fn cube_text(size: usize, map: impl Fn([f32; 3]) -> [f32; 3]) -> String {
    let step = (size - 1) as f32;
    let mut text = format!("LUT_3D_SIZE {size}\n");
    for blue in 0..size {
        for green in 0..size {
            for red in 0..size {
                let node = [red, green, blue].map(|index| index as f32 / step);
                let [r, g, b] = map(node);
                text.push_str(&format!("{r} {g} {b}\n"));
            }
        }
    }
    text
}

fn assert_close(actual: [f32; 3], expected: [f32; 3]) {
    for channel in 0..3 {
        assert!(
            (actual[channel] - expected[channel]).abs() <= TOLERANCE,
            "channel {channel}: {actual:?} != {expected:?}"
        );
    }
}

fn tiled_texel(atlas: &[f32], tiling: Tiling, [red, green, blue]: [usize; 3]) -> [f32; 3] {
    let width = tiling.width();
    let x = (blue % tiling.columns) * tiling.size + red;
    let y = (blue / tiling.columns) * tiling.size + green;
    let at = (y * width + x) * 3;
    [atlas[at], atlas[at + 1], atlas[at + 2]]
}

#[test]
fn trilinear_lookup_keeps_each_channel_in_its_own_axis() {
    let lut = parse_cube(&cube_text(17, linear)).expect("17 point cube parses");
    for point in [[0.13, 0.77, 0.41], [0.92, 0.04, 0.5], [0.0, 1.0, 0.0]] {
        assert_close(lut.apply(point), linear(point));
    }
}

#[test]
fn tiled_atlas_keeps_65_points_exact_and_matches_shader_addressing() {
    let lut = parse_cube_with_domain(&cube_text(65, linear)).expect("65 point cube parses");
    assert_eq!(lut.size, 65);
    let tiling = Tiling::of(65);
    assert_eq!((tiling.columns, tiling.rows), (9, 8));
    assert_eq!((tiling.width(), tiling.height()), (585, 520));
    let atlas = lut.tiled_rgb();
    assert_eq!(atlas.len(), tiling.width() * tiling.height() * 3);
    for node in [[0, 31, 16], [32, 0, 8], [5, 20, 64], [64, 64, 64]] {
        let expected = linear(node.map(|step| step as f32 / 64.0));
        assert_close(tiled_texel(&atlas, tiling, node), expected);
    }
}

#[test]
fn tiles_keep_17_and_33_point_tables_at_their_own_size() {
    for size in [17, 33] {
        let lut = parse_cube(&cube_text(size, linear)).expect("cube parses");
        assert_eq!(lut.size, size);
        let tiling = Tiling::of(size);
        assert!(tiling.width() <= 4096 && tiling.height() <= 4096);
        let atlas = lut.tiled_rgb();
        let node = [size - 1, 1, size / 2];
        let expected = linear(node.map(|step| step as f32 / (size - 1) as f32));
        assert_close(tiled_texel(&atlas, tiling, node), expected);
    }
}

#[test]
fn cube_info_reports_an_undeclared_domain_without_reducing_the_grid() {
    let info = Lut3d::cube_info(&cube_text(65, linear)).expect("65 point cube parses");
    assert_eq!(info.size, 65);
    assert!(!info.declared_domain);
}

#[test]
fn the_native_atlas_keeps_float_precision_that_an_eight_bit_atlas_would_round() {
    let text = cube_text(33, linear);
    let info = Lut3d::cube_info(&text).expect("33 point cube parses");
    assert_eq!(info.atlas_precision, "float32");
    let lut = parse_cube(&text).expect("33 point cube parses");
    let node = [3, 7, 29].map(|step| step as f32 / 32.0);
    assert_close(lut.apply(node), linear(node));
}

#[test]
fn one_dimensional_tables_are_rejected_with_a_clear_message() {
    let error = parse_cube("LUT_1D_SIZE 2\n0 0 0\n1 1 1\n").expect_err("1D table is rejected");
    assert_eq!(error, LutError::OneDimensional { line: 1 });
    assert!(error.to_string().contains("1D LUTs are not supported"));
}

#[test]
fn non_finite_entries_and_degenerate_domains_are_rejected() {
    let non_finite = "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\nnan 1 1\n";
    assert_eq!(parse_cube(non_finite), Err(LutError::Malformed { line: 9 }));
    let degenerate = "DOMAIN_MIN 1 1 1\nDOMAIN_MAX 1 1 1\nLUT_3D_SIZE 2\n";
    assert!(matches!(
        parse_cube(&format!("{degenerate}{}", "0 0 0\n".repeat(8))),
        Err(LutError::DegenerateDomain)
    ));
}

#[test]
fn a_65_point_atlas_is_laid_out_as_one_texture_within_a_2048_limit() {
    assert_eq!(plan_atlas(65, 2048), Ok(AtlasLayout::Tiled(Tiling::of(65))));
}

#[test]
fn a_65_point_atlas_on_a_32_texel_limit_is_unavailable_with_a_reason() {
    let error = plan_atlas(65, 32).expect_err("no layout fits 32 texel textures");
    assert!(matches!(error, AtlasUnavailable::TooManyBanks { .. }));
    assert!(error.to_string().contains("texture banks"));
}
