use framewell_core::compositor::Frame;
use framewell_core::model::{Media, Project, Us};
use framewell_core::render::Lut3d;
use framewell_core::render::fault::{Intent, Session};
use framewell_core::render::software::{FrameSource, render_frame_observed};
use serde_json::json;
use std::ops::Range;

const SECOND: Us = 1_000_000;
const SIZE: (usize, usize) = (4, 4);
const FLASH: Range<Us> = 2 * SECOND..2 * SECOND + SECOND / 10;
const TIMES: [Us; 8] = [
    0,
    SECOND,
    2 * SECOND - SECOND / 20,
    2 * SECOND,
    2 * SECOND + SECOND / 20,
    2 * SECOND + SECOND / 10,
    2 * SECOND + SECOND / 5 - SECOND / 20,
    3 * SECOND,
];

struct Decoder;

impl FrameSource for Decoder {
    fn frame(&self, _media: &Media, source_time_us: Us) -> Result<Frame, String> {
        let code = if FLASH.contains(&source_time_us) {
            0.95
        } else {
            0.4
        };
        Ok(Frame::from_fn(SIZE.0, SIZE.1, |x, y| {
            [code, code + 0.01 * x as f32, code - 0.01 * y as f32, 1.0]
        }))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        Err(format!("no LUT source for {path}"))
    }
}

fn project() -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [{"id": "a", "uri": "a.mp4", "kind": "video", "durationUs": 4 * SECOND}],
        "sequences": [{
            "id": "seq", "name": "Main", "fpsNum": 30, "fpsDen": 1,
            "width": SIZE.0, "height": SIZE.1,
            "tracks": [{"id": "v1", "kind": "video", "clips": [{
                "id": "shot", "mediaId": "a", "startUs": 0, "durationUs": 4 * SECOND,
                "sourceInUs": 0
            }]}]
        }]
    }))
    .expect("seek fixture")
}

fn render_with(project: &Project, time_us: Us, decoder: &Decoder) -> Frame {
    let mut session = Session::new(Intent::Export);
    let frame = render_frame_observed(project, time_us, SIZE, decoder, &mut session)
        .expect("frame renders");
    assert!(
        session.ledger().substitutions().is_empty(),
        "a stage was not drawn at {time_us} us: {:?}",
        session.ledger().substitutions()
    );
    frame
}

#[test]
fn sequential_random_seek_and_resumed_renders_produce_the_same_pixels_around_a_flash() {
    let project = project();
    let decoder = Decoder;
    let sequential: Vec<Frame> = TIMES
        .iter()
        .map(|&time_us| render_with(&project, time_us, &decoder))
        .collect();

    for index in [5, 0, 7, 2, 4, 1, 6, 3] {
        assert_eq!(
            render_with(&project, TIMES[index], &Decoder),
            sequential[index],
            "random seek to {} us differs",
            TIMES[index]
        );
    }

    let resumed_from = 4;
    let resumed: Vec<Frame> = TIMES[resumed_from..]
        .iter()
        .map(|&time_us| render_with(&project, time_us, &Decoder))
        .collect();
    assert_eq!(resumed.as_slice(), &sequential[resumed_from..]);

    assert_ne!(sequential[3], sequential[2], "the flash must be visible");
    for index in [1, 2, 5, 6, 7] {
        assert_eq!(
            sequential[index], sequential[0],
            "an unrelated frame changed at {} us",
            TIMES[index]
        );
    }
}
