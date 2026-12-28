use framewell_core::compositor::Frame;
use framewell_core::model::{
    Clip, ColourIntent, ColourStandard, ColourTags, ColourTransfer, Media, MediaKind, PreMapping,
    Project, Renderer, Sequence, SequenceColourPolicy, Track, TrackKind, Us,
};
use framewell_core::render::Lut3d;
use framewell_core::render::fault::{Intent, Session};
use framewell_core::render::hdr_display::{DisplayFacts, Transform, ViewerRequest, viewer_status};
use framewell_core::render::reference_frame::Diagnostic;
use framewell_core::render::software::{
    FrameSource, render_delivery_observed, render_diagnostics, render_preview_at,
};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

const SECOND: Us = 1_000_000;
const SIZE: (usize, usize) = (4, 4);
const TRACK_ID: &str = "video-1";

struct Patches;

impl FrameSource for Patches {
    fn frame(&self, media: &Media, _source_time_us: Us) -> Result<Frame, String> {
        let code = patch_code(&media.id).ok_or_else(|| format!("no patch for {}", media.id))?;
        Ok(Frame::from_fn(SIZE.0, SIZE.1, |_, _| {
            [code, code, code, 1.0]
        }))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        Err(format!("no LUT source for {path}"))
    }
}

fn patch_code(id: &str) -> Option<f32> {
    if let Some(index) = id.strip_prefix("sdr-") {
        return index
            .parse::<u8>()
            .ok()
            .map(|index| 0.2 + 0.05 * f32::from(index));
    }
    match id {
        "pq-1000" => Some(pq_signal(1000.0) as f32),
        "pq-2000" => Some(pq_signal(2000.0) as f32),
        "hlg-203" => Some(0.75),
        "hlg-721" => Some(0.95),
        "hot" => Some(1.2),
        "shared" => Some(pq_signal(1000.0) as f32),
        _ => None,
    }
}

fn pq_signal(nits: f64) -> f64 {
    let m1 = 2610.0 / 16384.0;
    let m2 = 2523.0 / 4096.0 * 128.0;
    let c1 = 3424.0 / 4096.0;
    let c2 = 2413.0 / 4096.0 * 32.0;
    let c3 = 2392.0 / 4096.0 * 32.0;
    let y = (nits / 10_000.0).powf(m1);
    ((c1 + c2 * y) / (1.0 + c3 * y)).powf(m2)
}

fn media(id: &str, transfer: ColourTransfer) -> Media {
    Media {
        id: id.into(),
        uri: format!("content://{id}"),
        duration_us: 20 * SECOND,
        kind: MediaKind::Video,
        colour: Some(ColourTags {
            standard: if transfer == ColourTransfer::Sdr {
                ColourStandard::Bt709
            } else {
                ColourStandard::Bt2020
            },
            transfer,
        }),
        ..Media::default()
    }
}

fn clip(id: &str, media_id: &str, start_us: Us) -> Clip {
    Clip {
        id: id.into(),
        media_id: Some(media_id.into()),
        start_us,
        duration_us: SECOND,
        ..Clip::default()
    }
}

fn sequence(id: &str, intent: ColourIntent, clips: Vec<Clip>) -> Sequence {
    Sequence {
        id: id.into(),
        colour_policy: SequenceColourPolicy {
            intent,
            ..SequenceColourPolicy::default()
        },
        tracks: vec![Track {
            id: TRACK_ID.into(),
            kind: TrackKind::Video,
            clips,
            ..Track::default()
        }],
        ..Sequence::default()
    }
}

fn project(media: Vec<Media>, sequences: Vec<Sequence>, active: &str) -> Project {
    Project {
        media,
        sequences,
        active_sequence_id: active.into(),
        ..Project::default()
    }
}

fn preview(project: &Project, time_us: Us) -> Frame {
    render_preview_at(project, time_us, SIZE, &Patches).expect("preview renders")
}

fn delivery(project: &Project, time_us: Us, transfer: ColourTransfer) -> Frame {
    let mut session = Session::new(Intent::Export);
    render_delivery_observed(project, time_us, SIZE, &Patches, &mut session, transfer)
        .expect("delivery renders")
}

fn single_patch(media_id: &str, transfer: ColourTransfer, pre_mapping: PreMapping) -> Frame {
    let mut patch = clip("patch", media_id, 0);
    patch.pre_mapping = pre_mapping;
    let rec709 = project(
        vec![media(media_id, transfer)],
        vec![sequence("main", ColourIntent::Rec709, vec![patch])],
        "main",
    );
    preview(&rec709, SECOND / 2)
}

fn sdr_clips(range: std::ops::Range<usize>, start_offset: usize) -> Vec<Clip> {
    range
        .map(|index| {
            clip(
                &format!("sdr-{index}"),
                &format!("sdr-{index}"),
                (index + start_offset) as Us * SECOND,
            )
        })
        .collect()
}

#[test]
fn m01_inserted_pq_and_hlg_clips_render_their_own_patches_and_leave_sdr_frames_unchanged() {
    let sdr_media: Vec<Media> = (0..10)
        .map(|index| media(&format!("sdr-{index}"), ColourTransfer::Sdr))
        .collect();
    let before = project(
        sdr_media.clone(),
        vec![sequence("main", ColourIntent::Rec709, sdr_clips(0..10, 0))],
        "main",
    );
    let mut inserted_clips = sdr_clips(0..5, 0);
    inserted_clips.push(clip("pq", "pq-1000", 5 * SECOND));
    inserted_clips.push(clip("hlg", "hlg-721", 6 * SECOND));
    inserted_clips.extend(sdr_clips(5..10, 2));
    let mut inserted_media = sdr_media;
    inserted_media.push(media("pq-1000", ColourTransfer::Pq));
    inserted_media.push(media("hlg-721", ColourTransfer::Hlg));
    let with_inserts = project(
        inserted_media,
        vec![sequence("main", ColourIntent::Rec709, inserted_clips)],
        "main",
    );
    assert_eq!(
        with_inserts.sequences[0].colour_policy.master(),
        Some(ColourIntent::Rec709)
    );

    for index in 0..10 {
        let before_time = index as Us * SECOND + SECOND / 2;
        let after_time = (if index < 5 { index } else { index + 2 }) as Us * SECOND + SECOND / 2;
        assert_eq!(
            preview(&with_inserts, after_time),
            preview(&before, before_time),
            "SDR clip {index} changed after the inserts"
        );
    }

    let pq_inserted = preview(&with_inserts, 5 * SECOND + SECOND / 2);
    let hlg_inserted = preview(&with_inserts, 6 * SECOND + SECOND / 2);
    let pq_patch = single_patch("pq-1000", ColourTransfer::Pq, PreMapping::default());
    let hlg_patch = single_patch("hlg-721", ColourTransfer::Hlg, PreMapping::default());
    assert_eq!(pq_inserted, pq_patch, "the PQ insert rendered differently");
    assert_eq!(
        hlg_inserted, hlg_patch,
        "the HLG insert rendered differently"
    );
    assert_ne!(
        single_patch("pq-2000", ColourTransfer::Pq, PreMapping::default()),
        pq_patch,
        "1,000 and 2,000 nit PQ patches collapsed to one SDR value"
    );
    assert_ne!(
        single_patch("hlg-203", ColourTransfer::Hlg, PreMapping::default()),
        hlg_patch,
        "HLG 203 and 721 nit patches collapsed to one SDR value"
    );
}

#[test]
fn m01_highlight_recovery_changes_an_inserted_hdr_patch_and_its_reset_restores_it() {
    let recovered = PreMapping {
        exposure_stops: 0.0,
        highlight_recovery: 0.8,
    };
    let reference = single_patch("pq-2000", ColourTransfer::Pq, PreMapping::default());
    let recovering = single_patch("pq-2000", ColourTransfer::Pq, recovered);
    assert_ne!(recovering, reference, "highlight recovery had no effect");
    assert_eq!(
        single_patch("pq-2000", ColourTransfer::Pq, PreMapping::default()),
        reference
    );
}

#[test]
fn m01_sdr_shoulder_matches_independent_absolute_reference_codes() {
    let cases = [
        ("pq-1000", ColourTransfer::Pq, 0.994_505_85),
        ("pq-2000", ColourTransfer::Pq, 0.996_306_7),
        ("hlg-203", ColourTransfer::Hlg, 0.971_053_2),
        ("hlg-721", ColourTransfer::Hlg, 0.993_250_2),
    ];
    for (media_id, transfer, expected) in cases {
        let actual = single_patch(media_id, transfer, PreMapping::default()).pixel(0, 0);
        for channel in actual.into_iter().take(3) {
            assert!(
                (channel - expected).abs() < 2e-5,
                "{media_id} mapped to {channel}, expected {expected}"
            );
        }
    }
}

#[test]
fn t22_and_m11_two_sequences_with_different_targets_render_isolated_frames_from_a_shared_asset() {
    let shared = media("shared", ColourTransfer::Pq);
    let pq_clips = vec![clip("a0", "shared", 0)];
    let sdr_clips = vec![clip("b0", "shared", 0)];
    let both = project(
        vec![shared.clone()],
        vec![
            sequence("pq", ColourIntent::Pq, pq_clips.clone()),
            sequence("sdr", ColourIntent::Rec709, sdr_clips.clone()),
        ],
        "pq",
    );
    let pq_alone = project(
        vec![shared.clone()],
        vec![sequence("pq", ColourIntent::Pq, pq_clips)],
        "pq",
    );
    let sdr_alone = project(
        vec![shared.clone()],
        vec![sequence("sdr", ColourIntent::Rec709, sdr_clips)],
        "sdr",
    );
    let at = SECOND / 2;
    let in_sequence = |project: &Project, id: &str| Project {
        active_sequence_id: id.into(),
        ..project.clone()
    };
    assert_eq!(
        delivery(&in_sequence(&both, "pq"), at, ColourTransfer::Pq),
        delivery(&pq_alone, at, ColourTransfer::Pq),
        "the PQ sequence picked up the SDR sibling"
    );
    assert_eq!(
        delivery(&in_sequence(&both, "sdr"), at, ColourTransfer::Sdr),
        delivery(&sdr_alone, at, ColourTransfer::Sdr),
        "the SDR sequence picked up the PQ sibling"
    );

    let mut changed = both.clone();
    changed.sequences[1].colour_policy.intent = ColourIntent::Pq;
    changed.sequences[1].tracks[0]
        .clips
        .push(clip("b1", "shared", SECOND));
    assert_eq!(
        delivery(&in_sequence(&changed, "pq"), at, ColourTransfer::Pq),
        delivery(&pq_alone, at, ColourTransfer::Pq),
        "editing the sibling sequence changed the PQ frame"
    );
}

#[test]
fn m15_clipping_overlays_are_refused_on_export_and_never_reach_the_deliverable() {
    let hot = project(
        vec![media("hot", ColourTransfer::Sdr)],
        vec![sequence(
            "main",
            ColourIntent::Rec709,
            vec![clip("hot", "hot", 0)],
        )],
        "main",
    );
    let deliverable = delivery(&hot, 0, ColourTransfer::Sdr);
    let mut export = Session::new(Intent::Export);
    assert!(
        render_diagnostics(&hot, 0, SIZE, &Patches, &mut export, Diagnostic::Clipping).is_err(),
        "an overlay was produced for export"
    );
    let mut diagnostic = Session::new(Intent::Diagnostic);
    let overlay = render_diagnostics(
        &hot,
        0,
        SIZE,
        &Patches,
        &mut diagnostic,
        Diagnostic::Clipping,
    )
    .expect("overlay renders");
    assert_ne!(overlay, deliverable, "the clipping overlay was not drawn");
    assert_eq!(
        delivery(&hot, 0, ColourTransfer::Sdr),
        deliverable,
        "the deliverable changed after an overlay render"
    );
}

fn hash_of(frame: &Frame) -> u64 {
    let mut hasher = DefaultHasher::new();
    for y in 0..frame.height() {
        for x in 0..frame.width() {
            for channel in frame.pixel(x, y) {
                channel.to_bits().hash(&mut hasher);
            }
        }
    }
    hasher.finish()
}

fn viewer_request(
    project: &Project,
    software: bool,
    media3: bool,
    display: DisplayFacts,
) -> ViewerRequest {
    ViewerRequest {
        project: Box::new(project.clone()),
        software,
        proxies: false,
        grade_unavailable: false,
        source: false,
        media3,
        media3_lut_eight_bit: false,
        display,
    }
}

#[test]
fn t09_viewer_and_master_hashes_hold_while_the_viewer_route_and_display_change() {
    let pq = project(
        vec![media("pq-1000", ColourTransfer::Pq)],
        vec![sequence(
            "main",
            ColourIntent::Pq,
            vec![clip("pq", "pq-1000", 0)],
        )],
        "main",
    );
    let master_before = hash_of(&delivery(&pq, 0, ColourTransfer::Pq));
    let viewer_before = hash_of(&preview(&pq, 0));
    let hdr_display = || DisplayFacts {
        hdr_types: Some(vec![2]),
        window_hdr: true,
        surface_hdr: false,
    };
    let media3 = viewer_status(
        &viewer_request(&pq, false, true, hdr_display()),
        Renderer::OpenGlEs,
    );
    let software = viewer_status(
        &viewer_request(&pq, true, false, hdr_display()),
        Renderer::Software,
    );
    assert_eq!(media3.transform, Transform::Approximate);
    assert_eq!(software.transform, Transform::SdrSimulation);
    assert_eq!(
        hash_of(&delivery(&pq, 0, ColourTransfer::Pq)),
        master_before,
        "the master changed when the viewer route changed"
    );
    assert_eq!(
        hash_of(&preview(&pq, 0)),
        viewer_before,
        "the software viewer changed when the viewer route changed"
    );
}
