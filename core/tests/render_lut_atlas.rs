use framewell_core::render::{Lut3d, LutError, parse_cube, parse_cube_with_domain};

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

#[test]
fn trilinear_lookup_keeps_each_channel_in_its_own_axis() {
    let lut = parse_cube(&cube_text(17, linear)).expect("17 point cube parses");
    for point in [[0.13, 0.77, 0.41], [0.92, 0.04, 0.5], [0.0, 1.0, 0.0]] {
        assert_close(lut.apply(point), linear(point));
    }
}

#[test]
fn atlas_keeps_17_and_33_point_tables_unchanged() {
    for size in [17, 33] {
        let lut = parse_cube(&cube_text(size, linear)).expect("cube parses");
        let fitted = lut.for_atlas();
        assert_eq!(fitted.lut.size, size);
        assert!(!fitted.approximated);
    }
}

#[test]
fn atlas_reduces_65_points_to_33_and_keeps_shared_nodes_exact() {
    let lut = parse_cube_with_domain(&cube_text(65, linear)).expect("65 point cube parses");
    assert_eq!(lut.size, 65);
    let fitted = lut.for_atlas();
    assert!(fitted.approximated);
    assert_eq!(fitted.lut.size, 33);
    for [red, green, blue] in [[0, 31, 16], [32, 0, 8], [5, 20, 31]] {
        let node = [red, green, blue].map(|step| step as f32 / 32.0);
        assert_close(fitted.lut.apply(node), linear(node));
    }
}

#[test]
fn cube_info_reports_the_atlas_reduction_and_undeclared_domain() {
    let info = Lut3d::cube_info(&cube_text(65, linear)).expect("65 point cube parses");
    assert_eq!((info.size, info.atlas_size), (65, 33));
    assert!(info.approximated);
    assert!(!info.declared_domain);
}

#[test]
fn the_native_atlas_keeps_float_precision_that_an_eight_bit_atlas_would_round() {
    let text = cube_text(33, linear);
    let info = Lut3d::cube_info(&text).expect("33 point cube parses");
    assert_eq!(info.atlas_precision, "float32");
    let fitted = parse_cube(&text).expect("33 point cube parses").for_atlas();
    let node = [3, 7, 29].map(|step| step as f32 / 32.0);
    assert_close(fitted.lut.apply(node), linear(node));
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
