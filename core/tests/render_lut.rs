use framewell_core::render::parse_cube;

const INVERTED_CORNER_CUBE: &str = concat!(
    "LUT_3D_SIZE 2\n",
    "0 0 0\n",
    "1 0 0\n",
    "0 1 0\n",
    "1 1 0\n",
    "0 0 1\n",
    "1 0 1\n",
    "0 1 1\n",
    "0 0 0\n",
);

fn assert_close3(actual: [f32; 3], expected: [f32; 3]) {
    for (value, want) in actual.iter().zip(expected) {
        assert!((value - want).abs() < 1e-4, "{actual:?} != {expected:?}");
    }
}

#[test]
fn parsed_cube_applies_trilinear_values_on_the_cpu_reference() {
    let lut = parse_cube(INVERTED_CORNER_CUBE).expect("cube parses");
    assert_close3(lut.apply([0.0, 0.0, 0.0]), [0.0, 0.0, 0.0]);
    assert_close3(lut.apply([1.0, 0.0, 0.0]), [1.0, 0.0, 0.0]);
    assert_close3(lut.apply([1.0, 1.0, 1.0]), [0.0, 0.0, 0.0]);
    assert_close3(lut.apply([0.5, 0.5, 0.5]), [0.375, 0.375, 0.375]);
}

#[test]
fn inputs_outside_the_unit_cube_clamp_to_its_edge() {
    let lut = parse_cube(INVERTED_CORNER_CUBE).expect("cube parses");
    assert_close3(lut.apply([2.0, -1.0, 0.5]), [1.0, 0.0, 0.5]);
}
