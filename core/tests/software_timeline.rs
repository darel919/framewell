use framewell_core::compositor::Frame;
use framewell_core::model::{
    BlendMode, Clip, ColourIntent, Media, MediaKind, Project, Sequence, Track, TrackKind,
    Transition, TransitionKind, Us,
};
use framewell_core::render::Lut3d;
use framewell_core::render::software::{FrameSource, render_frame};

const TOLERANCE: f32 = 1e-5;
const SECOND: Us = 1_000_000;
const SIZE: u32 = 4;

struct Shots;

impl FrameSource for Shots {
    fn frame(&self, media: &Media, source_time_us: Us) -> Result<Frame, String> {
        let grey = match media.id.as_str() {
            "ramp" => 0.2 * source_time_us as f32 / SECOND as f32,
            "flat" => 0.7,
            "half" => 0.5,
            other => return Err(format!("no shot for {other}")),
        };
        Ok(Frame::from_fn(SIZE as usize, SIZE as usize, |_, _| {
            [grey, grey, grey, 1.0]
        }))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        Err(format!("no LUT for {path}"))
    }
}

fn grey(value: f32) -> [f32; 4] {
    [value, value, value, 1.0]
}

fn media(id: &str) -> Media {
    Media {
        id: id.into(),
        uri: format!("{id}.mp4"),
        kind: MediaKind::Video,
        ..Media::default()
    }
}

fn clip(id: &str, media_id: &str, start_us: Us, duration_us: Us, source_in_us: Us) -> Clip {
    Clip {
        id: id.into(),
        media_id: Some(media_id.into()),
        start_us,
        duration_us,
        source_in_us,
        ..Clip::default()
    }
}

fn track(id: &str, clips: Vec<Clip>) -> Track {
    Track {
        id: id.into(),
        kind: TrackKind::Video,
        clips,
        ..Track::default()
    }
}

fn project(tracks: Vec<Track>) -> Project {
    Project {
        media: vec![media("ramp"), media("flat"), media("half")],
        active_sequence_id: "seq".into(),
        sequences: vec![Sequence {
            id: "seq".into(),
            width: SIZE,
            height: SIZE,
            colour_policy: framewell_core::model::SequenceColourPolicy {
                intent: ColourIntent::Rec709,
                ..Default::default()
            },
            tracks,
            ..Sequence::default()
        }],
        ..Project::default()
    }
}

fn frame_at(project: &Project, time_us: Us) -> Frame {
    render_frame(project, time_us, &Shots).expect("timeline frame renders")
}

fn assert_pixel(actual: [f32; 4], expected: [f32; 4], label: &str) {
    for (value, want) in actual.iter().zip(expected) {
        assert!(
            (value - want).abs() < TOLERANCE,
            "{label}: {actual:?} != {expected:?}"
        );
    }
}

#[test]
fn a_cut_and_a_gap_show_their_own_frames_at_every_boundary() {
    let project = project(vec![track(
        "v1",
        vec![
            clip("a", "ramp", 0, SECOND, SECOND),
            clip("b", "flat", SECOND * 3 / 2, SECOND, 0),
        ],
    )]);
    let cases = [
        (SECOND / 2, grey(0.3)),
        (SECOND - 1, grey(0.4)),
        (SECOND, grey(0.0)),
        (SECOND * 5 / 4, grey(0.0)),
        (SECOND * 3 / 2, grey(0.7)),
        (SECOND * 5 / 2 - 1, grey(0.7)),
        (SECOND * 5 / 2, grey(0.0)),
        (SECOND * 3, grey(0.0)),
    ];
    for (time, expected) in cases {
        let frame = frame_at(&project, time);
        assert_pixel(frame.pixel(0, 0), expected, &format!("time {time} us"));
    }
}

#[test]
fn speed_and_source_in_pick_the_source_frame_for_each_timeline_time() {
    let mut fast = clip("a", "ramp", 0, SECOND, SECOND);
    fast.speed = 2.0;
    let project = project(vec![track("v1", vec![fast])]);
    for (time, value) in [(SECOND / 4, 0.3), (SECOND / 2, 0.4), (SECOND * 3 / 4, 0.5)] {
        let frame = frame_at(&project, time);
        assert_pixel(frame.pixel(0, 0), grey(value), &format!("time {time} us"));
    }
}

fn screened_over_half(blend: BlendMode) -> Project {
    let mut upper = clip("top", "flat", 0, SECOND, 0);
    upper.blend_mode = blend;
    project(vec![
        track("v1", vec![clip("base", "half", 0, SECOND, 0)]),
        track("v2", vec![upper]),
    ])
}

#[test]
fn a_blend_mode_on_an_upper_layer_changes_the_timeline_frame_from_normal() {
    let screen = frame_at(&screened_over_half(BlendMode::Screen), SECOND / 2);
    let normal = frame_at(&screened_over_half(BlendMode::Normal), SECOND / 2);
    assert_pixel(screen.pixel(0, 0), grey(0.85), "screen");
    assert_pixel(normal.pixel(0, 0), grey(0.7), "normal");
}

fn transition(kind: TransitionKind) -> Transition {
    Transition {
        kind,
        duration_us: SECOND,
        ..Transition::default()
    }
}

fn single_clip(incoming: Option<Transition>, outgoing: Option<Transition>) -> Project {
    let edged = Clip {
        transition_in: incoming,
        transition_out: outgoing,
        ..clip("a", "flat", 0, SECOND, 0)
    };
    project(vec![track("v1", vec![edged])])
}

fn midpoint_expectation(kind: TransitionKind, x: usize) -> [f32; 4] {
    match kind {
        TransitionKind::Wipe if x < 2 => grey(0.7),
        TransitionKind::Wipe => grey(0.0),
        TransitionKind::FadeFromBlack | TransitionKind::CrossDissolve => grey(0.35),
    }
}

#[test]
fn every_transition_is_halfway_at_the_timeline_midpoint_on_either_edge() {
    for kind in [
        TransitionKind::FadeFromBlack,
        TransitionKind::CrossDissolve,
        TransitionKind::Wipe,
    ] {
        let incoming = frame_at(&single_clip(Some(transition(kind)), None), SECOND / 2);
        let outgoing = frame_at(&single_clip(None, Some(transition(kind))), SECOND / 2);
        for x in 0..SIZE as usize {
            let want = midpoint_expectation(kind, x);
            assert_pixel(
                incoming.pixel(x, 0),
                want,
                &format!("incoming {kind:?} x={x}"),
            );
            assert_pixel(
                outgoing.pixel(x, 0),
                want,
                &format!("outgoing {kind:?} x={x}"),
            );
        }
    }
}
