use framewell_core::color::difference::summary::{Coordinate, Limits};
use framewell_core::compositor::Frame;
use framewell_core::render::golden::block;
use framewell_core::render::golden::lossy::{
    Budget, Route, Verdict, budget_for, edge_mask, judge, split,
};
use framewell_core::render::golden::pixels::coordinates;

#[derive(Clone, Copy)]
struct Matrix {
    kr: f64,
    kb: f64,
}

const BT709: Matrix = Matrix {
    kr: 0.2126,
    kb: 0.0722,
};
const BT601: Matrix = Matrix {
    kr: 0.299,
    kb: 0.114,
};

const ORANGE: [f32; 3] = [0.8, 0.4, 0.2];
const BLUE: [f32; 3] = [0.1, 0.2, 0.9];
const YELLOW: [f32; 3] = [0.9, 0.9, 0.1];

const UNIFORM_BUDGET: Limits = Limits {
    mean: 0.5,
    max: 1.0,
};
const UNCONSTRAINED: Limits = Limits {
    mean: 255.0,
    max: 255.0,
};

fn fixture() -> Frame {
    Frame::from_fn(8, 8, |x, _| {
        let [red, green, blue] = if x < 4 {
            ORANGE
        } else if x.is_multiple_of(2) {
            BLUE
        } else {
            YELLOW
        };
        [red, green, blue, 1.0]
    })
}

fn encode(rgb: [f64; 3], matrix: Matrix) -> [f64; 3] {
    let kg = 1.0 - matrix.kr - matrix.kb;
    let luma = matrix.kr * rgb[0] + kg * rgb[1] + matrix.kb * rgb[2];
    [
        luma,
        (rgb[2] - luma) / (2.0 * (1.0 - matrix.kb)),
        (rgb[0] - luma) / (2.0 * (1.0 - matrix.kr)),
    ]
}

fn decode(ycc: [f64; 3], matrix: Matrix) -> [f64; 3] {
    let [luma, cb, cr] = ycc;
    let red = luma + 2.0 * (1.0 - matrix.kr) * cr;
    let blue = luma + 2.0 * (1.0 - matrix.kb) * cb;
    let kg = 1.0 - matrix.kr - matrix.kb;
    [red, (luma - matrix.kr * red - matrix.kb * blue) / kg, blue]
}

fn rgb64(pixel: [f32; 4]) -> [f64; 3] {
    let [red, green, blue, _] = pixel;
    [red, green, blue].map(f64::from)
}

fn subsampled(source: &Frame, encoding: Matrix, decoding: Matrix) -> Frame {
    let (width, height) = (source.width(), source.height());
    let ycc: Vec<[f64; 3]> = coordinates(width, height)
        .map(|(x, y)| encode(rgb64(source.pixel(x, y)), encoding))
        .collect();
    let at = |x: usize, y: usize| ycc[y * width + x];
    Frame::from_fn(width, height, |x, y| {
        let (origin_x, origin_y) = (x - x % 2, y - y % 2);
        let samples: Vec<[f64; 3]> = [(0, 0), (1, 0), (0, 1), (1, 1)]
            .into_iter()
            .map(|(dx, dy)| at(origin_x + dx, origin_y + dy))
            .collect();
        let cb = samples.iter().map(|sample| sample[1]).sum::<f64>() / 4.0;
        let cr = samples.iter().map(|sample| sample[2]).sum::<f64>() / 4.0;
        let [red, green, blue] = decode([at(x, y)[0], cb, cr], decoding);
        [red as f32, green as f32, blue as f32, 1.0]
    })
}

fn error_codes(reference: &Frame, sample: &Frame) -> Vec<(Coordinate, f64)> {
    coordinates(reference.width(), reference.height())
        .map(|(x, y)| {
            let (want, got) = (rgb64(reference.pixel(x, y)), rgb64(sample.pixel(x, y)));
            let worst = (0..3)
                .map(|channel| (want[channel] - got[channel]).abs() * 255.0)
                .fold(0.0, f64::max);
            ((x, y), worst)
        })
        .collect()
}

fn split_errors(reference: &Frame, sample: &Frame) -> framewell_core::render::golden::lossy::Split {
    let errors = error_codes(reference, sample);
    split(&errors, &edge_mask(reference), reference.width())
}

#[test]
fn subsampling_leaves_uniform_patches_exact_and_moves_the_error_to_edges() {
    let source = fixture();
    let floor = split_errors(&source, &subsampled(&source, BT709, BT709));
    let uniform = floor.uniform.expect("the fixture has uniform patches");
    let edge = floor.edge.expect("the fixture has edges");
    assert_eq!(uniform.count, 24);
    assert_eq!(edge.count, 40);
    assert!(uniform.max < 1e-6, "uniform max was {}", uniform.max);
    assert!(edge.max > 20.0, "edge max was {}", edge.max);
}

#[test]
fn a_bt601_matrix_fault_is_caught_by_the_uniform_budget() {
    let source = fixture();
    let faulty = subsampled(&source, BT709, BT601);
    let verdict = judge(
        Some(&split_errors(&source, &faulty)),
        Some(Budget {
            uniform: UNIFORM_BUDGET,
            edge: UNCONSTRAINED,
        }),
    );
    assert!(matches!(verdict, Verdict::Fail(_)), "{verdict:?}");
}

#[test]
fn a_matching_decode_passes_a_budget_and_no_budget_is_unqualified() {
    let source = fixture();
    let floor = split_errors(&source, &subsampled(&source, BT709, BT709));
    let budget = Budget {
        uniform: UNIFORM_BUDGET,
        edge: UNCONSTRAINED,
    };
    assert_eq!(judge(Some(&floor), Some(budget)), Verdict::Pass);
    assert_eq!(judge(Some(&floor), None), Verdict::Unqualified);
    assert_eq!(judge(None, Some(budget)), Verdict::Unmeasured);
}

#[test]
fn a_measured_route_budget_that_the_faulty_error_exceeds_fails() {
    let source = fixture();
    let faulty = subsampled(&source, BT709, BT601);
    let route = Route {
        codec: "video/hevc".into(),
        profile: "2".into(),
        bitrate: 12_000_000,
        device: "hardware".into(),
    };
    let table = [(
        route.clone(),
        Budget {
            uniform: UNIFORM_BUDGET,
            edge: UNCONSTRAINED,
        },
    )];
    let verdict = judge(
        Some(&split_errors(&source, &faulty)),
        budget_for(&table, &route),
    );
    assert!(matches!(verdict, Verdict::Fail(_)), "{verdict:?}");
}

#[test]
fn a_part_without_samples_is_reported_as_uncovered_not_as_a_pass() {
    let flat = Frame::from_fn(4, 4, |_, _| [0.5, 0.5, 0.5, 1.0]);
    let split = split_errors(&flat, &flat);
    assert!(split.edge.is_none());
    let budget = Budget {
        uniform: UNIFORM_BUDGET,
        edge: UNCONSTRAINED,
    };
    assert_eq!(judge(Some(&split), Some(budget)), Verdict::Unmeasured);
}

#[test]
fn budgets_are_looked_up_per_codec_profile_bitrate_and_device() {
    let measured = Route {
        codec: "video/avc".into(),
        profile: "high".into(),
        bitrate: 8_000_000,
        device: "reference-a".into(),
    };
    let other_device = Route {
        device: "reference-b".into(),
        ..measured.clone()
    };
    let budget = Budget {
        uniform: UNIFORM_BUDGET,
        edge: UNCONSTRAINED,
    };
    let table = [(measured.clone(), budget)];
    assert_eq!(budget_for(&table, &measured), Some(budget));
    assert_eq!(budget_for(&table, &other_device), None);
}

#[test]
fn block_centres_of_an_eight_bit_sdr_edge_fixture_sample_only_uniform_pixels() {
    let dark = 16.0_f32 / 255.0;
    let light = 235.0_f32 / 255.0;
    let pattern = Frame::from_fn(4, 4, |x, y| {
        let value = if (x + y).is_multiple_of(2) {
            dark
        } else {
            light
        };
        [value, value, value, 1.0]
    });
    let enlarged = block::upscale(&pattern);
    let width = enlarged.width();
    let edges = edge_mask(&enlarged);
    for (x, y) in coordinates(4, 4) {
        let centre = (x * 64 + 32, y * 64 + 32);
        assert!(!edges[centre.1 * width + centre.0], "centre {centre:?}");
    }
    assert!(edges[32 * width + 63], "the block border is an edge");
    assert!(edges[32 * width + 64], "the block border is an edge");
    assert!(
        !edges[32 * width],
        "the frame border has no outside neighbour"
    );
}
