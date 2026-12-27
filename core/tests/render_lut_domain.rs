use framewell_core::compositor::{Domain, Frame, Layer, Output, compose};
use framewell_core::model::Clip;
use framewell_core::render::grain::GrainAtlas;
use framewell_core::render::{LutError, parse_cube, parse_cube_with_domain};
use std::sync::OnceLock;

const RAMP: &str = concat!(
    "DOMAIN_MIN -1 -1 -1\n",
    "DOMAIN_MAX 1 1 1\n",
    "LUT_3D_SIZE 2\n",
    "0 0 0\n",
    "1 0 0\n",
    "0 1 0\n",
    "1 1 0\n",
    "0 0 1\n",
    "1 0 1\n",
    "0 1 1\n",
    "1 1 1\n",
);

fn assert_close3(actual: [f32; 3], expected: [f32; 3]) {
    for (value, want) in actual.iter().zip(expected) {
        assert!((*value - want).abs() < 1e-5, "{actual:?} != {expected:?}");
    }
}

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

#[test]
fn a_declared_domain_maps_inputs_before_the_table_is_read() {
    let lut = parse_cube_with_domain(RAMP).expect("cube with domain parses");
    assert_close3(lut.apply([0.0, 0.0, 0.0]), [0.5, 0.5, 0.5]);
    assert_close3(lut.apply([0.5, -1.0, 1.0]), [0.75, 0.0, 1.0]);
    assert_close3(lut.apply([-3.0, 3.0, 0.0]), [0.0, 1.0, 0.5]);
}

#[test]
fn table_values_keep_their_full_range() {
    let text = format!("LUT_3D_SIZE 2\n{}", "2 2 2\n".repeat(8));
    let lut = parse_cube_with_domain(&text).expect("cube parses");
    assert_close3(lut.apply([0.5, 0.5, 0.5]), [2.0, 2.0, 2.0]);
}

#[test]
fn a_domain_whose_maximum_is_not_above_its_minimum_is_rejected() {
    let text = RAMP.replace("DOMAIN_MIN -1 -1 -1", "DOMAIN_MIN 1 1 1");
    assert_eq!(
        parse_cube_with_domain(&text),
        Err(LutError::DegenerateDomain)
    );
}

#[test]
fn the_shipping_parse_preserves_the_declared_domain_and_clamps_outside_it() {
    let lut = parse_cube(RAMP).expect("cube with domain parses");
    assert_eq!(lut.domain.min, [-1.0; 3]);
    assert_eq!(lut.domain.max, [1.0; 3]);
    assert_close3(lut.apply([0.0, 0.0, 0.0]), [0.5, 0.5, 0.5]);
    assert_close3(lut.apply([0.5, 0.0, 1.0]), [0.75, 0.5, 1.0]);
    assert_close3(lut.apply([-2.0, 2.0, -0.5]), [0.0, 1.0, 0.25]);
}

fn grid_65() -> String {
    let mut text = String::from("LUT_3D_SIZE 65\n");
    for blue in 0..65 {
        for green in 0..65 {
            for red in 0..65 {
                let entry = [red, green, blue].map(|step| step as f32 / 64.0);
                text.push_str(&format!("{} {} {}\n", entry[0], entry[1], entry[2]));
            }
        }
    }
    text
}

#[test]
fn the_shipping_parse_keeps_a_65_point_grid_exact() {
    let text = grid_65();
    let full = parse_cube_with_domain(&text).expect("65 point cube parses");
    assert_eq!(full.size, 65);
    assert_eq!(full.rgb.len(), 65 * 65 * 65 * 3);
    let shipping = parse_cube(&text).expect("65 point cube parses on the shipping path");
    assert_eq!(shipping.size, 65);
}

#[test]
fn the_software_compositor_applies_the_declared_domain() {
    let lut = parse_cube_with_domain(RAMP).expect("cube with domain parses");
    let source = Frame::new(1, 1, vec![[0.5, 0.5, 0.5, 1.0]]).expect("one pixel frame");
    let clip = Clip::default();
    let layers = [Layer {
        source: &source,
        clip: &clip,
        lut: Some(&lut),
        transition: None,
    }];
    let output = Output {
        width: 1,
        height: 1,
        time_us: 0,
        domain: Domain::Display,
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    };
    let frame = compose(&layers, output, atlas());
    let pixel = frame.pixel(0, 0);
    assert_close3([pixel[0], pixel[1], pixel[2]], [0.75, 0.75, 0.75]);
}

const IDENTITY: &str = concat!(
    "LUT_3D_SIZE 2\n",
    "0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n",
);

#[test]
fn a_look_keeps_a_pq_highlight_above_sdr_white_through_the_residual() {
    use framewell_core::color::hdr::pq_oetf;
    use framewell_core::color::master::Master;
    use framewell_core::model::{DEFAULT_GRAPHICS_WHITE_NITS, SourceProfile};

    let identity = parse_cube(IDENTITY).expect("identity cube parses");
    let highlight = Frame::new(1, 1, vec![[pq_oetf(1000.0) as f32; 4]]).expect("one pixel");
    let clip = Clip {
        source_profile: SourceProfile::Pq,
        ..Clip::default()
    };
    let layers = [Layer {
        source: &highlight,
        clip: &clip,
        lut: Some(&identity),
        transition: None,
    }];
    let output = Output {
        width: 1,
        height: 1,
        time_us: 0,
        domain: Domain::Mastered(Master::Pq),
        graphics_white_nits: DEFAULT_GRAPHICS_WHITE_NITS,
    };
    let frame = compose(&layers, output, atlas());
    let expected = 1.0;
    let [red, green, blue, _] = frame.pixel(0, 0);
    for value in [red, green, blue] {
        assert!((value - expected).abs() < 1e-4, "{value} != {expected}");
    }
}

#[test]
fn an_identity_look_keeps_an_above_white_value_through_the_residual() {
    let identity = parse_cube(IDENTITY).expect("identity cube parses");
    assert_close3(identity.apply_look([2.0, 0.5, 2.0]), [2.0, 0.5, 2.0]);
}
