use framewell_core::compositor::{Frame, blend_pair, estimate, interpolate};
use framewell_core::model::{Media, Project, Us};
use framewell_core::render::Lut3d;
use framewell_core::render::gles::frame_plan;
use framewell_core::render::software::preview::preview_needs;
use framewell_core::render::software::{FrameSource, render_frame};
use serde_json::json;
use std::cell::RefCell;

const FRAME_US: Us = 100_000;
const WIDTH: usize = 128;
const HEIGHT: usize = 72;

fn square(left: usize) -> Frame {
    Frame::from_fn(WIDTH, HEIGHT, |x, y| {
        let inside = (left..left + 24).contains(&x) && (24..48).contains(&y);
        let value = if inside { 1.0 } else { 0.1 + 0.0005 * x as f32 };
        [value, value, value, 1.0]
    })
}

fn square_at(time_us: Us) -> Frame {
    square(20 + (12 * time_us / FRAME_US) as usize)
}

struct Moving(RefCell<Vec<Us>>);

impl FrameSource for Moving {
    fn frame(&self, _media: &Media, source_time_us: Us) -> Result<Frame, String> {
        self.0.borrow_mut().push(source_time_us);
        Ok(square_at(source_time_us))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        Err(format!("no LUT source for {path}"))
    }
}

fn project(smooth_retime: bool) -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [{
            "id": "a", "uri": "a.mp4", "kind": "video",
            "durationUs": 10 * FRAME_US, "width": WIDTH, "height": HEIGHT,
            "frameRate": {"num": 10, "den": 1}
        }],
        "sequences": [{
            "id": "seq", "name": "Main", "fpsNum": 30, "fpsDen": 1,
            "width": WIDTH, "height": HEIGHT,
            "tracks": [{"id": "v1", "kind": "video", "clips": [{
                "id": "clip", "mediaId": "a", "startUs": 0, "durationUs": 2_000_000,
                "sourceInUs": 0, "speed": 0.5, "smoothRetime": smooth_retime
            }]}]
        }]
    }))
    .expect("project fixture")
}

#[test]
fn a_blended_frame_moves_the_square_instead_of_ghosting_it() {
    let (first, second) = (square_at(FRAME_US), square_at(2 * FRAME_US));
    let middle = blend_pair("middle", &first, &second, 0.5).expect("blend");
    assert!(middle.pixel(50, 36)[0] > 0.95);
    assert!(middle.pixel(34, 36)[0] < 0.3);
    assert!(middle.pixel(66, 36)[0] < 0.3);
}

#[test]
fn weights_zero_and_one_return_the_two_source_frames() {
    let (first, second) = (square_at(FRAME_US), square_at(2 * FRAME_US));
    let field = estimate(&first, &second).expect("field");
    let start = interpolate(&field, &first, &second, 0.0).expect("start");
    let end = interpolate(&field, &first, &second, 1.0).expect("end");
    for (x, y) in [(40, 36), (70, 36), (110, 10)] {
        assert!((start.pixel(x, y)[0] - first.pixel(x, y)[0]).abs() < 0.05);
        assert!((end.pixel(x, y)[0] - second.pixel(x, y)[0]).abs() < 0.05);
    }
}

#[test]
fn identical_frames_blend_to_themselves_and_different_sizes_fail() {
    let still = square_at(FRAME_US);
    let same = blend_pair("still", &still, &still, 0.5).expect("blend");
    assert!((same.pixel(40, 36)[0] - 1.0).abs() < 1e-3);
    let small = Frame::from_fn(8, 8, |_, _| [0.0; 4]);
    assert!(blend_pair("size", &still, &small, 0.5).is_err());
}

#[test]
fn software_preview_asks_for_both_neighbouring_frames_and_blends_them() {
    let project = project(true);
    let needs = preview_needs(&project, 3 * FRAME_US).expect("needs");
    let times: Vec<Us> = needs.iter().map(|need| need.source_us).collect();
    assert_eq!(times, [FRAME_US, 2 * FRAME_US]);
    let source = Moving(RefCell::default());
    let frame = render_frame(&project, 3 * FRAME_US, &source).expect("frame");
    assert_eq!(*source.0.borrow(), [FRAME_US, 2 * FRAME_US]);
    assert!(frame.pixel(50, 36)[0] > 0.9);
    assert!(frame.pixel(34, 36)[0] < 0.3);
}

#[test]
fn the_switch_off_keeps_a_single_frame_per_layer() {
    let project = project(false);
    let needs = preview_needs(&project, 3 * FRAME_US).expect("needs");
    assert_eq!(needs.len(), 1);
}

#[test]
fn the_gpu_plan_carries_one_source_with_both_frame_times() {
    let project = project(true);
    let plan = frame_plan(&project, 3 * FRAME_US, (WIDTH, HEIGHT), false, true).expect("plan");
    let sources: Vec<_> = plan.sources().collect();
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].source_us, FRAME_US);
    let blend = sources[0].blend.expect("blend");
    assert_eq!((blend.lower_us, blend.upper_us), (FRAME_US, 2 * FRAME_US));
    assert!((blend.weight - 0.5).abs() < 1e-6);
}

#[test]
fn frames_on_the_source_grid_are_not_blended() {
    let project = project(true);
    let plan = frame_plan(&project, 4 * FRAME_US, (WIDTH, HEIGHT), false, true).expect("plan");
    assert!(plan.sources().all(|need| need.blend.is_none()));
}
