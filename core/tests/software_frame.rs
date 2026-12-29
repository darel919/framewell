use framewell_core::color::reference::{reference_rec709_eotf, reference_rec709_oetf};
use framewell_core::compositor::Frame;
use framewell_core::model::{Media, Project, Us};
use framewell_core::render::Lut3d;
use framewell_core::render::software::{FrameSource, render_frame};
use serde_json::{Value, json};

const SECOND: Us = 1_000_000;

struct Stills(Vec<(&'static str, Frame)>);

impl FrameSource for Stills {
    fn frame(&self, media: &Media, _source_time_us: Us) -> Result<Frame, String> {
        self.0
            .iter()
            .find(|(id, _)| *id == media.id)
            .map(|(_, frame)| frame.clone())
            .ok_or_else(|| format!("no still for {}", media.id))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        Err(format!("no LUT source for {path}"))
    }
}

struct Unavailable;

impl FrameSource for Unavailable {
    fn frame(&self, _media: &Media, _source_time_us: Us) -> Result<Frame, String> {
        Err("decoder unavailable".to_string())
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        Err(format!("no LUT source for {path}"))
    }
}

fn solid(grey: f32) -> Frame {
    Frame::from_fn(4, 4, |_, _| [grey, grey, grey, 1.0])
}

fn reference_over(backdrop: f32, source: f32, source_alpha: f32) -> f32 {
    let backdrop = reference_rec709_eotf(f64::from(backdrop));
    let source = reference_rec709_eotf(f64::from(source));
    reference_rec709_oetf(
        backdrop * (1.0 - f64::from(source_alpha)) + source * f64::from(source_alpha),
    ) as f32
}

fn project(tracks: Value) -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [
            {"id": "a", "uri": "a.mp4", "kind": "video"},
            {"id": "b", "uri": "b.mp4", "kind": "video"}
        ],
        "sequences": [{
            "id": "seq",
            "name": "Main",
            "fpsNum": 30,
            "fpsDen": 1,
            "width": 4,
            "height": 4,
            "colourPolicy": {"intent": "rec709"},
            "tracks": tracks
        }]
    }))
    .expect("project fixture")
}

fn render(project: &Project, time_us: Us, source: &dyn FrameSource) -> Frame {
    render_frame(project, time_us, source).expect("frame renders")
}

fn assert_everywhere(frame: &Frame, expected: [f32; 4]) {
    for y in 0..frame.height() {
        for x in 0..frame.width() {
            let actual = frame.pixel(x, y);
            for (value, want) in actual.iter().zip(expected) {
                assert!(
                    (*value - want).abs() < 1e-5,
                    "pixel ({x}, {y}) is {actual:?}, expected {expected:?}"
                );
            }
        }
    }
}

#[test]
fn visible_clips_stack_bottom_to_top_and_uncovered_time_is_black() {
    let project = project(json!([
        {"id": "v1", "kind": "video", "clips": [{
            "id": "first", "mediaId": "a", "startUs": 0, "durationUs": SECOND,
            "sourceInUs": 0,
            "transitionIn": {"kind": "fadeFromBlack", "durationUs": SECOND / 2}
        }]},
        {"id": "v2", "kind": "video", "clips": [{
            "id": "second", "mediaId": "b", "startUs": SECOND / 2,
            "durationUs": SECOND, "sourceInUs": 0,
            "transform": {"opacity": 0.5}
        }]}
    ]));
    let source = Stills(vec![("a", solid(0.8)), ("b", solid(0.2))]);
    let faded = reference_over(0.0, 0.8, 0.5);
    let stacked = reference_over(0.8, 0.2, 0.5);
    assert_everywhere(
        &render(&project, SECOND / 4, &source),
        [faded, faded, faded, 1.0],
    );
    assert_everywhere(
        &render(&project, 3 * SECOND / 4, &source),
        [stacked, stacked, stacked, 1.0],
    );
    assert_everywhere(
        &render(&project, 7 * SECOND / 4, &source),
        [0.0, 0.0, 0.0, 1.0],
    );
}

#[test]
fn adjustment_grades_the_tracks_beneath_it() {
    let project = project(json!([
        {"id": "v1", "kind": "video", "clips": [{
            "id": "picture", "mediaId": "a", "startUs": 0, "durationUs": SECOND,
            "sourceInUs": 0
        }]},
        {"id": "v2", "kind": "video", "clips": [{
            "id": "grade", "kind": "adjustment", "startUs": 0, "durationUs": SECOND,
            "color": {"gain": [0.5, 0.5, 0.5]}
        }]}
    ]));
    let source = Stills(vec![("a", solid(0.8))]);
    assert_everywhere(&render(&project, SECOND / 2, &source), [0.4, 0.4, 0.4, 1.0]);
}

#[test]
fn a_failing_frame_source_fails_the_whole_frame() {
    let project = project(json!([
        {"id": "v1", "kind": "video", "clips": [{
            "id": "picture", "mediaId": "a", "startUs": 0, "durationUs": SECOND,
            "sourceInUs": 0
        }]}
    ]));
    let error = render_frame(&project, SECOND / 2, &Unavailable)
        .expect_err("a frame source failure must not be drawn as black");
    assert_eq!(error, "decoder unavailable");
}
