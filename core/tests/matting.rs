use framewell_core::compositor::Frame;
use framewell_core::edit::{Command, History, TimelineEdit, apply};
use framewell_core::matting::source_key;
use framewell_core::model::{BackgroundMatte, Clip, ColourTransfer, Media, Project, Us};
use framewell_core::render::Lut3d;
use framewell_core::render::fault::{Intent, Session};
use framewell_core::render::software::{FrameSource, render_delivery_observed, render_preview_at};
use serde_json::json;

struct Picture;

impl FrameSource for Picture {
    fn frame(&self, _media: &Media, _source_time_us: Us) -> Result<Frame, String> {
        Ok(Frame::from_fn(1, 1, |_, _| [0.25, 0.5, 0.75, 1.0]))
    }

    fn lut(&self, _path: &str) -> Result<Lut3d, String> {
        Err("No LUT in this sequence".into())
    }
}

fn clip(project: &Project) -> &Clip {
    &project.sequences[0].tracks[0].clips[0]
}

#[test]
fn reopened_mask_edit_undoes_and_missing_masks_hold_export_without_hiding_preview() {
    let mut project: Project = serde_json::from_value(json!({
        "activeSequenceId": "s",
        "media": [{
            "id": "m", "kind": "video", "uri": "m.mp4", "durationUs": 1_000_000,
            "width": 1, "height": 1, "colour": {"standard": "BT709", "transfer": "SDR"}
        }],
        "sequences": [{
            "id": "s", "width": 1, "height": 1, "colourPolicy": {"intent": "rec709"},
            "tracks": [{"id": "v", "clips": [{"id": "c", "mediaId": "m", "durationUs": 1_000_000}]}]
        }]
    }))
    .expect("old project");
    assert_eq!(clip(&project).background_matte, None);
    let expected = render_preview_at(&project, 0, (1, 1), &Picture).expect("plain preview");
    let matte = BackgroundMatte {
        source_key: source_key(&project.media[0]),
        mask_digest: "0".repeat(64),
    };
    let command = Command::timeline(
        "s",
        TimelineEdit::SetBackgroundMatte {
            clip_id: "c".into(),
            matte: Some(matte.clone()),
        },
    );
    let mut history = History::new(5);
    history.record(command.undo_scope().expect("undo scope"), project.clone());
    apply(&mut project, command).expect("apply matte reference");
    let snapshot = serde_json::to_value(project).expect("saved project");
    let reopened: Project = serde_json::from_value(snapshot).expect("reopened project");
    assert_eq!(clip(&reopened).background_matte, Some(matte));
    let preview =
        render_preview_at(&reopened, 0, (1, 1), &Picture).expect("unmatted preview fallback");
    assert_eq!(preview, expected);
    let mut session = Session::new(Intent::Export);
    render_delivery_observed(
        &reopened,
        0,
        (1, 1),
        &Picture,
        &mut session,
        ColourTransfer::Sdr,
    )
    .expect("export records the missing mask");
    assert!(
        session
            .ledger()
            .refusals()
            .any(|fault| fault.stage == "backgroundMatte")
    );
    assert!(framewell_core::matting::export_problem(
        &reopened,
        Some((0, 1))
    ));
    let undo = history
        .prepare_undo(&reopened, "s")
        .expect("undo succeeds")
        .expect("undo step");
    assert_eq!(clip(&history.commit(undo)).background_matte, None);
}
