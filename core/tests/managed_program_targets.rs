use framewell_core::color::reference::{reference_rec709_eotf, reference_rec709_oetf};
use framewell_core::compositor::Frame;
use framewell_core::model::{ColourStandard, ColourTags, ColourTransfer, Media, Project, Us};
use framewell_core::render::Lut3d;
use framewell_core::render::fault::{Intent, Session};
use framewell_core::render::parse_cube;
use framewell_core::render::software::{FrameSource, render_frame_observed};
use serde_json::json;

const SECOND: Us = 1_000_000;
const SIZE: usize = 4;
const LOOK: &str = "managed-look.cube";
const INVERT_CUBE: &str = "LUT_3D_SIZE 2\n1 1 1\n0 1 1\n1 0 1\n0 0 1\n1 1 0\n0 1 0\n1 0 0\n0 0 0\n";
const TIMESTAMPS: [Us; 3] = [SECOND / 4, 3 * SECOND / 5, 9 * SECOND / 10];

struct ManagedSource;

impl FrameSource for ManagedSource {
    fn frame(&self, _media: &Media, _source_time_us: Us) -> Result<Frame, String> {
        Ok(Frame::from_fn(SIZE, SIZE, |x, y| {
            [0.2 + 0.1 * x as f32, 0.3 + 0.1 * y as f32, 0.5, 1.0]
        })
        .with_colour(Some(ColourTags {
            standard: ColourStandard::Bt709,
            transfer: ColourTransfer::Sdr,
        })))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        if path == LOOK {
            parse_cube(INVERT_CUBE).map_err(|error| error.to_string())
        } else {
            Err(format!("no LUT source for {path}"))
        }
    }
}

fn project() -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [{
            "id": "source", "uri": "source.mp4", "kind": "video",
            "colour": {"standard": "BT709", "transfer": "SDR"}
        }],
        "sequences": [{
            "id": "seq", "name": "Managed target", "fpsNum": 30, "fpsDen": 1,
            "width": SIZE, "height": SIZE,
            "colourPolicy": {"intent": "rec709"},
            "tracks": [
                {"id": "video", "kind": "video", "clips": [{
                    "id": "graded", "mediaId": "source", "startUs": 0,
                    "durationUs": SECOND, "sourceInUs": 0,
                    "color": {"lift": [0.05, 0.0, -0.05], "gain": [1.1, 1.0, 0.9]},
                    "lutPath": LOOK, "lutIntensity": 1.0, "mask": {},
                    "transitionOut": {"kind": "crossDissolve", "durationUs": SECOND / 2}
                }]},
                {"id": "adjustment", "kind": "video", "clips": [{
                    "id": "adjust", "kind": "adjustment", "startUs": 0,
                    "durationUs": SECOND, "color": {"gain": [0.9, 0.95, 1.0]}
                }]}
            ]
        }]
    }))
    .expect("managed target project")
}

fn source_colour(x: usize, y: usize) -> [f32; 3] {
    [0.2 + 0.1 * x as f32, 0.3 + 0.1 * y as f32, 0.5]
}

fn expected_colour(x: usize, y: usize, time_us: Us) -> [f32; 3] {
    let [red, green, blue] = source_colour(x, y);
    let mask_inside = (1..=2).contains(&x) && (1..=2).contains(&y);
    let base = if mask_inside {
        let graded = [
            1.1 * (red + 0.05 * (1.0 - red)),
            green,
            0.9 * (blue - 0.05 * (1.0 - blue)),
        ];
        [1.0 - graded[0], 1.0 - graded[1], 1.0 - graded[2]]
    } else {
        [red, green, blue]
    };
    let adjusted = [0.9 * base[0], 0.95 * base[1], base[2]];
    let transition_alpha =
        f64::from(((SECOND - time_us) as f32 / (SECOND / 2) as f32).clamp(0.0, 1.0));
    adjusted.map(|channel| {
        reference_rec709_oetf(reference_rec709_eotf(f64::from(channel)) * transition_alpha) as f32
    })
}

#[test]
fn managed_grade_mask_lut_adjustment_and_transition_match_targets_at_three_timestamps() {
    let project = project();
    for time_us in TIMESTAMPS {
        let mut session = Session::new(Intent::Export);
        let frame = render_frame_observed(
            &project,
            time_us,
            (SIZE, SIZE),
            &ManagedSource,
            &mut session,
        )
        .expect("managed program renders");
        assert!(session.ledger().substitutions().is_empty());
        for y in 0..SIZE {
            for x in 0..SIZE {
                let actual = frame.pixel(x, y);
                let expected = expected_colour(x, y, time_us);
                for (channel, (value, target)) in actual.into_iter().zip(expected).enumerate() {
                    assert!(
                        (value - target).abs() < 1e-5,
                        "pixel ({x}, {y}) channel {channel} at {time_us} us: {value} vs {target}"
                    );
                }
                assert!((actual[3] - 1.0).abs() < 1e-6);
            }
        }
    }
}
