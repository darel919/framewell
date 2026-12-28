use framewell_core::color::reference::{reference_rec709_eotf, reference_rec709_oetf};
use framewell_core::compositor::Frame;
use framewell_core::model::{Media, Project, Us};
use framewell_core::render::fault::{Intent, Session, publish};
use framewell_core::render::software::{FrameSource, render_frame_at, render_frame_observed};
use framewell_core::render::{Lut3d, parse_cube};
use serde_json::{Value, json};

const SECOND: Us = 1_000_000;
const SIZE: (usize, usize) = (4, 4);
const LOOK: &str = "look.cube";
const INVERT_CUBE: &str = "LUT_3D_SIZE 2\n1 1 1\n0 1 1\n1 0 1\n0 0 1\n1 1 0\n0 1 0\n1 0 0\n0 0 0\n";
const TIMESTAMPS: [Us; 3] = [SECOND / 4, 3 * SECOND / 5, 9 * SECOND / 10];

struct Still;

impl FrameSource for Still {
    fn frame(&self, _media: &Media, _source_time_us: Us) -> Result<Frame, String> {
        Ok(Frame::from_fn(SIZE.0, SIZE.1, |x, y| {
            [0.2 + 0.1 * x as f32, 0.3 + 0.1 * y as f32, 0.5, 1.0]
        }))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        if path == LOOK {
            parse_cube(INVERT_CUBE).map_err(|_| "the look LUT is malformed".to_owned())
        } else {
            Err(format!("no LUT source for {path}"))
        }
    }
}

fn project(stacked: bool) -> Project {
    let base = if stacked {
        json!({
            "id": "base", "mediaId": "a", "startUs": 0, "durationUs": SECOND,
            "sourceInUs": 0,
            "color": {"lift": [0.05, 0.0, -0.05], "gain": [1.1, 1.0, 0.9]},
            "lutPath": LOOK, "lutIntensity": 1.0,
            "mask": {},
            "transitionOut": {"kind": "crossDissolve", "durationUs": SECOND / 2}
        })
    } else {
        json!({
            "id": "base", "mediaId": "a", "startUs": 0, "durationUs": SECOND,
            "sourceInUs": 0
        })
    };
    let mut tracks = vec![json!({"id": "v1", "kind": "video", "clips": [base]})];
    if stacked {
        tracks.push(json!({"id": "v2", "kind": "video", "clips": [{
            "id": "adjust", "kind": "adjustment", "startUs": 0, "durationUs": SECOND,
            "color": {"gain": [0.9, 0.95, 1.0]}
        }]}));
    }
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [{"id": "a", "uri": "a.mp4", "kind": "video"}],
        "sequences": [{
            "id": "seq", "name": "Main", "fpsNum": 30, "fpsDen": 1,
            "width": SIZE.0, "height": SIZE.1,
            "colourPolicy": {"intent": "rec709"},
            "tracks": Value::Array(tracks)
        }]
    }))
    .expect("project fixture")
}

fn observed(project: &Project, time_us: Us) -> Frame {
    let mut session = Session::new(Intent::Export);
    let frame = render_frame_observed(project, time_us, SIZE, &Still, &mut session)
        .expect("program renders");
    assert!(
        session.ledger().substitutions().is_empty(),
        "a scheduled stage was not drawn at {time_us} us: {:?}",
        session.ledger().substitutions()
    );
    assert!(publish(&session, || ()).is_ok());
    frame
}

#[test]
fn grade_masked_look_adjustment_and_transition_match_an_independent_render_at_three_timestamps() {
    let stacked = project(true);
    let bare = project(false);
    for time_us in TIMESTAMPS {
        let first = observed(&stacked, time_us);
        let independent =
            render_frame_at(&stacked, time_us, SIZE, &Still).expect("independent program renders");
        assert_eq!(first, independent, "program differs at {time_us} us");
        assert_eq!(
            first,
            observed(&stacked, time_us),
            "a repeated render differs at {time_us} us"
        );
        assert_ne!(
            first,
            observed(&bare, time_us),
            "the stacked stages changed nothing at {time_us} us"
        );
    }
}

fn source_colour(x: usize, y: usize) -> [f32; 3] {
    [0.2 + 0.1 * x as f32, 0.3 + 0.1 * y as f32, 0.5]
}

fn inside_mask(x: usize, y: usize) -> bool {
    (1..=2).contains(&x) && (1..=2).contains(&y)
}

fn graded_colour(x: usize, y: usize) -> [f32; 3] {
    let [red, green, blue] = source_colour(x, y);
    [
        (1.1 * (0.95 * red + 0.05)).clamp(0.0, 1.0),
        green,
        (0.9 * (1.05 * blue - 0.05)).clamp(0.0, 1.0),
    ]
}

fn base_colour(x: usize, y: usize) -> [f32; 3] {
    if inside_mask(x, y) {
        graded_colour(x, y).map(|channel| 1.0 - channel)
    } else {
        source_colour(x, y)
    }
}

fn out_dissolve_alpha(time_us: Us) -> f32 {
    ((SECOND - time_us) as f32 / (SECOND / 2) as f32).clamp(0.0, 1.0)
}

fn reference_composite_channel(code: f32, alpha: f32) -> f32 {
    let linear = reference_rec709_eotf(f64::from(code)) * f64::from(alpha);
    reference_rec709_oetf(linear) as f32
}

#[test]
fn masked_grade_look_and_adjustment_match_analytic_values_at_three_timestamps() {
    let project = project(true);
    for time_us in TIMESTAMPS {
        let frame = observed(&project, time_us);
        let alpha = out_dissolve_alpha(time_us);
        for y in 0..SIZE.1 {
            for x in 0..SIZE.0 {
                let [red, green, blue] = base_colour(x, y);
                let adjusted = [(0.9 * red).min(1.0), (0.95 * green).min(1.0), blue.min(1.0)];
                let expected = adjusted.map(|channel| reference_composite_channel(channel, alpha));
                let actual = frame.pixel(x, y);
                for (channel, (value, wanted)) in actual.into_iter().zip(expected).enumerate() {
                    assert!(
                        (value - wanted).abs() < 1e-5,
                        "pixel ({x}, {y}) channel {channel} at {time_us} us: {value} vs {wanted}"
                    );
                }
                assert!((actual[3] - 1.0).abs() < 1e-6);
            }
        }
    }
}

fn out_dissolve_project() -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [{"id": "a", "uri": "a.mp4", "kind": "video"}],
        "sequences": [{
            "id": "seq", "name": "Main", "fpsNum": 30, "fpsDen": 1,
            "width": SIZE.0, "height": SIZE.1,
            "colourPolicy": {"intent": "rec709"},
            "tracks": [{"id": "v1", "kind": "video", "clips": [{
                "id": "base", "mediaId": "a", "startUs": 0, "durationUs": SECOND,
                "sourceInUs": 0,
                "transitionOut": {"kind": "crossDissolve", "durationUs": SECOND / 2}
            }]}]
        }]
    }))
    .expect("dissolve fixture")
}

#[test]
fn t05_out_dissolve_renders_the_absolute_alpha_at_three_timestamps() {
    let project = out_dissolve_project();
    for time_us in TIMESTAMPS {
        let frame = render_frame_at(&project, time_us, SIZE, &Still).expect("dissolve renders");
        let alpha = out_dissolve_alpha(time_us);
        for y in 0..SIZE.1 {
            for x in 0..SIZE.0 {
                let expected = [
                    reference_composite_channel(0.2 + 0.1 * x as f32, alpha),
                    reference_composite_channel(0.3 + 0.1 * y as f32, alpha),
                    reference_composite_channel(0.5, alpha),
                    1.0,
                ];
                for (channel, (actual, wanted)) in
                    frame.pixel(x, y).into_iter().zip(expected).enumerate()
                {
                    assert!(
                        (actual - wanted).abs() < 1e-5,
                        "pixel ({x}, {y}) channel {channel} at {time_us} us: {actual} vs {wanted}"
                    );
                }
            }
        }
    }
}
