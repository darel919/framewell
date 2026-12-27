use framewell_core::color::hdr::pq_oetf;
use framewell_core::compositor::Frame;
use framewell_core::edit::{Command, TimelineEdit, apply};
use framewell_core::model::{ColourIntent, FIRST_SEQUENCE_ID, Media, PreMapping, Project, Us};
use framewell_core::render::Lut3d;
use framewell_core::render::software::{FrameSource, render_preview_at};
use framewell_core::store::ProjectStore;
use serde_json::json;
use std::fs;

fn project() -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": FIRST_SEQUENCE_ID,
        "media": [{
            "id": "m", "kind": "video", "uri": "m.mp4", "durationUs": 1_000_000,
            "width": 64, "height": 64,
            "colour": {"standard": "BT2020", "transfer": "PQ"},
        }],
        "sequences": [{
            "id": FIRST_SEQUENCE_ID, "width": 64, "height": 64,
            "tracks": [{"id": "v", "kind": "video", "clips": [{
                "id": "c", "mediaId": "m", "startUs": 0, "durationUs": 1_000_000,
            }]}],
        }],
    }))
    .expect("test project")
}

fn clip_pre_mapping(project: &Project) -> PreMapping {
    project.sequences[0].tracks[0].clips[0].pre_mapping
}

fn set_pre_mapping(project: &mut Project, mapping: PreMapping) {
    apply(
        project,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::SetPreMapping {
                clip_id: "c".into(),
                mapping,
            },
        ),
    )
    .expect("pre-mapping edit");
}

#[test]
fn highlight_recovery_survives_save_and_reopen_and_reset_returns_the_default() {
    let dir =
        std::env::temp_dir().join(format!("framewell-highlight-reopen-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let mut edited = project();
    let mut store = ProjectStore::create(&dir, &edited).expect("create project");
    let recovered = PreMapping {
        exposure_stops: 0.0,
        highlight_recovery: 0.8,
    };
    set_pre_mapping(&mut edited, recovered);
    store.save(&edited).expect("save recovery");
    let (mut store, mut reopened, _) = ProjectStore::open(&dir).expect("reopen recovery");
    assert_eq!(clip_pre_mapping(&reopened), recovered);
    set_pre_mapping(&mut reopened, PreMapping::default());
    store.save(&reopened).expect("save reset");
    let (_, after_reset, _) = ProjectStore::open(&dir).expect("reopen reset");
    assert_eq!(clip_pre_mapping(&after_reset), PreMapping::default());
    let _ = fs::remove_dir_all(&dir);
}

struct TwoThousandNits;

impl FrameSource for TwoThousandNits {
    fn frame(&self, _media: &Media, _source_time_us: Us) -> Result<Frame, String> {
        let code = pq_oetf(2000.0) as f32;
        Ok(Frame::from_fn(4, 4, |_, _| [code, code, code, 1.0]))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        Err(format!("no LUT source for {path}"))
    }
}

fn preview_pixels(project: &Project) -> Frame {
    render_preview_at(project, 0, (4, 4), &TwoThousandNits).expect("preview renders")
}

#[test]
fn m07_recovered_highlights_render_the_same_pixels_after_reopen_and_reset_renders_the_default() {
    let dir =
        std::env::temp_dir().join(format!("framewell-highlight-pixels-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let mut edited = project();
    edited.sequences[0].colour_policy.intent = ColourIntent::Rec709;
    let default_pixels = preview_pixels(&edited);
    let mut store = ProjectStore::create(&dir, &edited).expect("create project");
    let recovered = PreMapping {
        exposure_stops: 0.0,
        highlight_recovery: 0.8,
    };
    set_pre_mapping(&mut edited, recovered);
    let recovered_pixels = preview_pixels(&edited);
    assert_ne!(
        recovered_pixels, default_pixels,
        "highlight recovery left the 2,000 nit pixels unchanged"
    );
    store.save(&edited).expect("save recovery");
    let (mut store, mut reopened, _) = ProjectStore::open(&dir).expect("reopen recovery");
    assert_eq!(
        preview_pixels(&reopened),
        recovered_pixels,
        "reopened recovery renders different pixels"
    );
    set_pre_mapping(&mut reopened, PreMapping::default());
    store.save(&reopened).expect("save reset");
    let (_, after_reset, _) = ProjectStore::open(&dir).expect("reopen reset");
    assert_eq!(
        preview_pixels(&after_reset),
        default_pixels,
        "saved reset does not render the default pixels"
    );
    let _ = fs::remove_dir_all(&dir);
}
