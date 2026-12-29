use framewell_core::compositor::Frame;
use framewell_core::model::{ColourStandard, ColourTags, ColourTransfer, Media, Project, Us};
use framewell_core::playback::call as playback_call;
use framewell_core::render::fault::{Intent, Session};
use framewell_core::render::software::{
    FrameSource, render_delivery_observed, render_frame_observed,
};
use serde_json::{Value, json};

const SECOND: Us = 1_000_000;
const PORTRAIT: (usize, usize) = (9, 16);
const TOLERANCE: f32 = 1e-3;

struct MarkedStill;

impl FrameSource for MarkedStill {
    fn frame(&self, _media: &Media, _source_time_us: Us) -> Result<Frame, String> {
        Ok(Frame::from_fn(4, 4, |x, y| {
            if x == 0 && y == 0 {
                [1.0, 1.0, 1.0, 1.0]
            } else {
                [0.1, 0.1, 0.1, 1.0]
            }
        }))
    }

    fn lut(&self, path: &str) -> Result<framewell_core::render::Lut3d, String> {
        Err(format!("no LUT source for {path}"))
    }
}

fn portrait_project(rotation_degrees: f32) -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [{"id": "a", "uri": "a.mp4", "kind": "video"}],
        "sequences": [{
            "id": "seq", "name": "Portrait", "fpsNum": 30, "fpsDen": 1,
            "width": PORTRAIT.0, "height": PORTRAIT.1,
            "tracks": [{"id": "v1", "kind": "video", "clips": [{
                "id": "portrait", "mediaId": "a", "startUs": 0, "durationUs": SECOND,
                "sourceInUs": 0,
                "transform": {"rotation": rotation_degrees}
            }]}]
        }]
    }))
    .expect("portrait project fixture")
}

fn rendered(project: &Project) -> Frame {
    let mut session = Session::new(Intent::Export);
    let frame = render_frame_observed(project, SECOND / 2, PORTRAIT, &MarkedStill, &mut session)
        .expect("portrait frame renders");
    assert!(
        session.ledger().substitutions().is_empty(),
        "a scheduled stage was not drawn: {:?}",
        session.ledger().substitutions()
    );
    frame
}

fn assert_same_pixels(actual: &Frame, expected: &Frame, label: &str) {
    for y in 0..PORTRAIT.1 {
        for x in 0..PORTRAIT.0 {
            let a = actual.pixel(x, y);
            let e = expected.pixel(x, y);
            for (channel, (got, want)) in a.iter().zip(e.iter()).take(3).enumerate() {
                assert!(
                    (got - want).abs() <= TOLERANCE,
                    "{label}: pixel ({x}, {y}) channel {channel} was {got} but expected {want}"
                );
            }
        }
    }
}

#[test]
fn a_quarter_turn_moves_the_portrait_picture_and_a_full_turn_returns_it() {
    let upright = rendered(&portrait_project(0.0));
    let quarter = rendered(&portrait_project(90.0));
    let full = rendered(&portrait_project(360.0));
    assert_ne!(
        upright, quarter,
        "the quarter turn left the orientation unchanged"
    );
    assert_same_pixels(&full, &upright, "full turn");
}

fn playback_pieces(project: &Project) -> Vec<Value> {
    playback_call(json!({
        "op": "dissolveTail",
        "project": project,
        "trackId": "v1",
        "windowStartUs": 0,
        "windowEndUs": 4 * SECOND,
    }))
    .expect("dissolve tail request succeeds")
    .as_array()
    .expect("pieces are an array")
    .clone()
}

#[test]
fn a_portrait_hold_samples_the_last_source_frame_under_the_dissolve() {
    let project: Project = serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [
            {"id": "a", "uri": "a.mp4", "kind": "video", "durationUs": 2 * SECOND},
            {"id": "b", "uri": "b.mp4", "kind": "video", "durationUs": 10 * SECOND}
        ],
        "sequences": [{
            "id": "seq", "name": "Portrait", "fpsNum": 30, "fpsDen": 1,
            "width": PORTRAIT.0, "height": PORTRAIT.1,
            "tracks": [{"id": "v1", "kind": "video", "clips": [
                {"id": "a-0", "mediaId": "a", "startUs": 0, "durationUs": 2 * SECOND, "sourceInUs": 0},
                {"id": "b-2", "mediaId": "b", "startUs": 2 * SECOND, "durationUs": 2 * SECOND,
                 "sourceInUs": 0,
                 "transitionIn": {"kind": "crossDissolve", "durationUs": SECOND / 2}}
            ]}]
        }]
    }))
    .expect("portrait hold fixture");
    let pieces = playback_pieces(&project);
    let hold = pieces
        .iter()
        .find(|piece| piece["kind"] == json!("hold"))
        .expect("the outgoing portrait clip holds its last frame");
    assert_eq!(hold["startUs"], json!(2 * SECOND));
    assert_eq!(hold["endUs"], json!(2 * SECOND + SECOND / 2));
    assert_eq!(hold["sourceUs"], json!(2 * SECOND - 1));
}

struct RotatedHoldSource;

impl FrameSource for RotatedHoldSource {
    fn frame(&self, media: &Media, source_time_us: Us) -> Result<Frame, String> {
        if media.id != "a" || source_time_us != 2 * SECOND - 1 {
            return Err("the held portrait frame requested an unexpected source sample".into());
        }
        let rotation = media
            .video_tracks
            .iter()
            .find(|track| Some(track.index) == media.selected_video_track_index)
            .map(|track| track.rotation)
            .ok_or_else(|| "the selected source track has no rotation".to_owned())?;
        if rotation != 90 {
            return Err("the selected source track is not rotated by 90 degrees".into());
        }
        let raw = Frame::new(
            3,
            2,
            vec![
                [0.8, 0.1, 0.1, 1.0],
                [0.1, 0.8, 0.1, 1.0],
                [0.1, 0.1, 0.8, 1.0],
                [0.8, 0.8, 0.1, 1.0],
                [0.8, 0.1, 0.8, 1.0],
                [0.1, 0.8, 0.8, 1.0],
            ],
        )
        .ok_or_else(|| "the raw portrait frame is invalid".to_owned())?;
        let oriented =
            Frame::from_fn(2, 3, |x, y| raw.pixel(y, 1 - x)).with_colour(Some(ColourTags {
                standard: ColourStandard::Bt709,
                transfer: ColourTransfer::Sdr,
            }));
        Ok(oriented)
    }

    fn lut(&self, path: &str) -> Result<framewell_core::render::Lut3d, String> {
        Err(format!("no LUT source for {path}"))
    }
}

#[test]
fn a_rotated_portrait_hold_uses_the_last_source_pts_and_preserves_its_colour_pattern() {
    let project: Project = serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [
            {
                "id": "a", "uri": "a.mp4", "kind": "video", "durationUs": 2000000,
                "width": 3, "height": 2, "selectedVideoTrackIndex": 0,
                "videoTracks": [{"index": 0, "mime": "video/avc", "width": 3, "height": 2, "rotation": 90}],
                "colour": {"standard": "BT709", "transfer": "SDR"}
            },
            {"id": "b", "uri": "b.mp4", "kind": "video", "durationUs": 10000000}
        ],
        "sequences": [{
            "id": "seq", "name": "Portrait", "fpsNum": 30, "fpsDen": 1,
            "width": 2, "height": 3, "colourPolicy": {"intent": "rec709"},
            "tracks": [{"id": "v1", "kind": "video", "clips": [
                {"id": "a-0", "mediaId": "a", "startUs": 0, "durationUs": 2000000, "sourceInUs": 0},
                {"id": "b-2", "mediaId": "b", "startUs": 2000000, "durationUs": 2000000, "sourceInUs": 0,
                 "transitionIn": {"kind": "crossDissolve", "durationUs": 500000}}
            ]}]
        }]
    }))
    .expect("rotated held portrait project");
    let hold = playback_pieces(&project)
        .into_iter()
        .find(|piece| piece["kind"] == json!("hold"))
        .expect("the outgoing portrait frame is held");
    let source_us = hold["sourceUs"].as_i64().expect("held source PTS");
    assert_eq!(source_us, 2 * SECOND - 1);

    let mut session = Session::new(Intent::Export);
    let frame = render_delivery_observed(
        &project,
        source_us,
        (2, 3),
        &RotatedHoldSource,
        &mut session,
        ColourTransfer::Sdr,
    )
    .expect("the held source frame renders");
    assert!(session.ledger().substitutions().is_empty());
    assert_eq!((frame.width(), frame.height()), (2, 3));

    let expected = [
        [[0.8, 0.8, 0.1], [0.8, 0.1, 0.1]],
        [[0.8, 0.1, 0.8], [0.1, 0.8, 0.1]],
        [[0.1, 0.8, 0.8], [0.1, 0.1, 0.8]],
    ];
    for (y, row) in expected.into_iter().enumerate() {
        for (x, wanted) in row.into_iter().enumerate() {
            let actual = frame.pixel(x, y);
            for (channel, value) in actual.into_iter().take(3).enumerate() {
                assert!((value - wanted[channel]).abs() < 1e-5);
            }
            assert!((actual[3] - 1.0).abs() < 1e-6);
        }
    }
}
