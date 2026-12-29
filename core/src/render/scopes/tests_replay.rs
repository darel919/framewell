use super::gate::{Verdict, judge};
use super::measurement::{Measurement, measure};
use super::plan::{Prepared, prepare};
use super::replay::frame_rgb;
use super::signal::{Depth, Signal};
use super::tap::Tap;
use super::wire::{RouteRequest, route};
use crate::compositor::Frame;
use crate::model::{
    Clip, ClipKind, ColorGrade, ColourIntent, GradeMask, Media, MediaKind, Project, Renderer,
    Sequence, TextStyle, Track, TrackKind, Transition, TransitionKind, Us,
};
use crate::render::Lut3d;
use crate::render::software::{FrameSource, render_frame_at};
use serde_json::{Value, json};

pub(super) const SIZE: (usize, usize) = (8, 8);
pub(super) const SECOND: Us = 1_000_000;
const PATCH_CODE: f32 = 0.580_689;
pub(super) const WHITE: u32 = 0xFFFF_FFFF;
const RED: u32 = 0xFFFF_0000;

pub(super) struct Patch;

impl FrameSource for Patch {
    fn frame(&self, media: &Media, _source_time_us: Us) -> Result<Frame, String> {
        if media.id != "patch" {
            return Err(format!("no source for {}", media.id));
        }
        Ok(Frame::from_fn(SIZE.0, SIZE.1, |_, _| {
            [PATCH_CODE, PATCH_CODE, PATCH_CODE, 1.0]
        }))
    }

    fn text(
        &self,
        style: &TextStyle,
        size: (usize, usize),
        _scale: f32,
    ) -> Result<Option<Frame>, String> {
        let argb = style.color_argb;
        let channel = |shift: u32| ((argb >> shift) & 0xFF) as f32 / 255.0;
        let pixel = [channel(16), channel(8), channel(0), channel(24)];
        Ok(Some(Frame::from_fn(size.0, size.1, |_, _| pixel)))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        Err(format!("no LUT for {path}"))
    }
}

pub(super) fn base_clip() -> Clip {
    Clip {
        id: "patch-clip".into(),
        kind: ClipKind::Media,
        media_id: Some("patch".into()),
        duration_us: 2 * SECOND,
        ..Clip::default()
    }
}

pub(super) fn graded(mut clip: Clip) -> Clip {
    clip.color = ColorGrade {
        gain: [0.5; 3],
        ..ColorGrade::default()
    };
    clip
}

pub(super) fn title_clip(argb: u32) -> Clip {
    Clip {
        id: "title".into(),
        kind: ClipKind::Title,
        duration_us: 2 * SECOND,
        transition_in: Some(Transition {
            kind: TransitionKind::CrossDissolve,
            duration_us: SECOND / 2,
            ..Transition::default()
        }),
        text: Some(TextStyle {
            content: "T".into(),
            size: 24.0,
            color_argb: argb,
            background_argb: 0,
            bold: false,
            x: 0.5,
            y: 0.5,
        }),
        ..Clip::default()
    }
}

pub(super) fn project(base: Clip, title: Clip) -> Project {
    Project {
        media: vec![Media {
            id: "patch".into(),
            kind: MediaKind::Video,
            ..Media::default()
        }],
        active_sequence_id: "seq".into(),
        sequences: vec![Sequence {
            id: "seq".into(),
            width: SIZE.0 as u32,
            height: SIZE.1 as u32,
            tracks: vec![
                Track {
                    id: "v1".into(),
                    kind: TrackKind::Video,
                    clips: vec![base],
                    ..Track::default()
                },
                Track {
                    id: "v2".into(),
                    kind: TrackKind::Video,
                    clips: vec![title],
                    ..Track::default()
                },
            ],
            ..Sequence::default()
        }],
        ..Project::default()
    }
}

pub(super) fn sdr_master(mut project: Project) -> Project {
    project.sequences[0].colour_policy.intent = ColourIntent::Rec709;
    project
}

pub(super) fn bins(frame: &Frame) -> Measurement {
    measure(
        frame.width(),
        frame.height(),
        Signal::Pq,
        Depth::Ten,
        &frame_rgb(frame),
    )
    .expect("frame measures")
}

pub(super) fn program(project: &Project, time_us: Us) -> Measurement {
    let frame = render_frame_at(project, time_us, SIZE, &Patch).expect("program renders");
    bins(&frame)
}

fn clip_only(project: &Project, time_us: Us) -> Measurement {
    let prepared = prepare(project, Tap::Clip, Some("patch-clip"), time_us).expect("clip");
    let frame = render_frame_at(&prepared.project, time_us, SIZE, &Patch).expect("clip renders");
    bins(&frame)
}

#[test]
fn clip_scope_ignores_other_tracks_while_program_sees_every_stage() {
    let mid_dissolve = SECOND / 4;
    let baseline = project(base_clip(), title_clip(WHITE));
    let retitled = project(base_clip(), title_clip(RED));
    let regraded = project(graded(base_clip()), title_clip(WHITE));

    assert_eq!(
        clip_only(&baseline, mid_dissolve).histogram,
        clip_only(&retitled, mid_dissolve).histogram
    );
    assert_ne!(
        program(&baseline, mid_dissolve).histogram,
        program(&retitled, mid_dissolve).histogram
    );
    assert_ne!(
        clip_only(&baseline, mid_dissolve).histogram,
        clip_only(&regraded, mid_dissolve).histogram
    );
    assert_ne!(
        program(&baseline, mid_dissolve).histogram,
        program(&regraded, mid_dissolve).histogram
    );
}

#[test]
fn a_half_width_mask_and_a_dissolve_change_program_only_where_they_apply() {
    let mid_dissolve = SECOND / 4;
    let after_dissolve = SECOND;
    let baseline = project(graded(base_clip()), title_clip(WHITE));
    let masked_base = Clip {
        mask: Some(GradeMask {
            width: 0.5,
            ..GradeMask::default()
        }),
        ..graded(base_clip())
    };
    let masked = project(masked_base, title_clip(WHITE));
    let undissolved = project(
        graded(base_clip()),
        Clip {
            transition_in: None,
            ..title_clip(WHITE)
        },
    );

    assert_ne!(
        program(&baseline, mid_dissolve).histogram,
        program(&masked, mid_dissolve).histogram
    );
    assert_ne!(
        program(&baseline, mid_dissolve).histogram,
        program(&undissolved, mid_dissolve).histogram
    );
    assert_eq!(
        program(&baseline, after_dissolve).histogram,
        program(&undissolved, after_dissolve).histogram
    );
}

#[test]
fn source_request_is_unchanged_by_grade_and_title_edits() {
    let time = SECOND / 4;
    let baseline = project(base_clip(), title_clip(WHITE));
    let edited = project(graded(base_clip()), title_clip(RED));
    let before: Prepared<'_> =
        prepare(&baseline, Tap::Source, Some("patch-clip"), time).expect("source request");
    let after: Prepared<'_> =
        prepare(&edited, Tap::Source, Some("patch-clip"), time).expect("source request");
    assert_eq!(before.needs, after.needs);
    assert_eq!(before.route, after.route);
}

#[test]
fn renderer_choice_does_not_change_program_bins() {
    let time = SECOND / 4;
    let automatic = project(base_clip(), title_clip(WHITE));
    let mut software = project(base_clip(), title_clip(WHITE));
    software.renderer = Renderer::Software;
    assert_eq!(
        program(&automatic, time).histogram,
        program(&software, time).histogram
    );
}

#[test]
fn a_response_computed_before_a_seek_is_late() {
    let scene = project(base_clip(), title_clip(WHITE));
    let earlier = prepare(&scene, Tap::Clip, Some("patch-clip"), SECOND / 4)
        .expect("earlier")
        .identity
        .key();
    let current = prepare(&scene, Tap::Clip, Some("patch-clip"), SECOND / 2)
        .expect("current")
        .identity
        .key();
    assert_eq!(judge(&current, &earlier), Verdict::Late);
    assert_eq!(judge(&current, &current), Verdict::Current);
}

#[test]
fn route_decides_in_rust_that_an_earlier_response_is_late() {
    let scene = project(base_clip(), title_clip(WHITE));
    let earlier = prepare(&scene, Tap::Clip, Some("patch-clip"), SECOND / 4)
        .expect("earlier")
        .identity
        .key();
    let request: RouteRequest = serde_json::from_value(json!({
        "project": serde_json::to_value(&scene).expect("project json"),
        "tap": "clip",
        "clipId": "patch-clip",
        "timeUs": SECOND / 2,
        "cadence": "playback",
        "responseIdentity": earlier,
    }))
    .expect("route request");
    let value: Value = route(request).expect("route reply");
    assert_eq!(value["verdict"], "late");
}

#[test]
fn a_preview_route_change_makes_an_earlier_scope_response_late() {
    let scene = sdr_master(project(base_clip(), title_clip(WHITE)));
    let project_json = serde_json::to_value(&scene).expect("project json");
    let ready = route(
        serde_json::from_value(json!({
            "project": project_json,
            "tap": "program",
            "timeUs": SECOND / 4,
            "plan": { "nativePreview": true },
        }))
        .expect("ready request"),
    )
    .expect("ready route");
    let changed = route(
        serde_json::from_value(json!({
            "project": serde_json::to_value(&scene).expect("project json"),
            "tap": "program",
            "timeUs": SECOND / 4,
            "previewDegraded": true,
            "plan": { "nativePreview": true },
            "responseIdentity": ready["identity"],
        }))
        .expect("changed request"),
    )
    .expect("changed route");
    assert_eq!(changed["verdict"], "late");
}

#[test]
fn program_scope_keeps_the_requested_preview_timestamp_for_time_based_stages() {
    let scene = sdr_master(project(base_clip(), title_clip(WHITE)));
    let requested = SECOND / 4 + 4_000;
    let prepared = prepare(&scene, Tap::Program, None, requested).expect("program request");
    assert_eq!(prepared.time_us, requested);
    assert_eq!(prepared.evidence.frame_index, 8);
}

#[test]
fn a_grade_or_renderer_change_makes_an_earlier_program_response_late() {
    let program_key = |project: &Project| {
        prepare(project, Tap::Program, None, SECOND / 4)
            .expect("program request")
            .identity
            .key()
    };
    let current = program_key(&project(base_clip(), title_clip(WHITE)));
    let graded_key = program_key(&project(graded(base_clip()), title_clip(WHITE)));
    let mut software = project(base_clip(), title_clip(WHITE));
    software.renderer = Renderer::Software;
    let software_key = program_key(&software);
    assert_eq!(judge(&graded_key, &current), Verdict::Late);
    assert_eq!(judge(&software_key, &current), Verdict::Late);
}
