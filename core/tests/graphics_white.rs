use framewell_core::compositor::Frame;
use framewell_core::edit::{Command, TimelineEdit, apply};
use framewell_core::model::{FIRST_SEQUENCE_ID, Media, Project, TextStyle, Us};
use framewell_core::render::Lut3d;
use framewell_core::render::software::FrameSource;

#[test]
fn an_unsupported_graphics_white_is_rejected_and_leaves_the_project_unchanged() {
    let mut project = Project::default();
    let before = project.clone();
    let command = Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::SetGraphicsWhite { nits: 250 },
    );
    assert!(apply(&mut project, command).is_err());
    assert_eq!(project, before);
}

struct TitleRaster;

impl FrameSource for TitleRaster {
    fn frame(&self, _: &Media, _: Us) -> Result<Frame, String> {
        Err("unexpected media in title test".into())
    }

    fn text(
        &self,
        _: &TextStyle,
        (width, height): (usize, usize),
        _: f32,
    ) -> Result<Option<Frame>, String> {
        Ok(Some(Frame::from_fn(width, height, |_, _| [1.0; 4])))
    }

    fn lut(&self, _: &str) -> Result<Lut3d, String> {
        Err("unexpected LUT in title test".into())
    }
}

fn rendered_title_pixel(project: &Project) -> [f32; 4] {
    use framewell_core::model::ColourTransfer;
    use framewell_core::render::fault::{Intent, Session};
    use framewell_core::render::software::render_delivery_observed;

    render_delivery_observed(
        project,
        0,
        (1, 1),
        &TitleRaster,
        &mut Session::new(Intent::Export),
        ColourTransfer::Pq,
    )
    .unwrap()
    .pixel(0, 0)
}

#[test]
fn title_delivery_and_gpu_planning_use_the_sequence_setting() {
    use framewell_core::color::hdr::pq_eotf;
    use framewell_core::render::gles::{Input, frame_plan};
    use serde_json::json;

    let mut project: Project = serde_json::from_value(json!({
        "sequences": [{
            "id": FIRST_SEQUENCE_ID, "width": 1, "height": 1, "colourPolicy": {"intent": "pq"},
            "tracks": [{"id": "v", "clips": [{
                "id": "title", "kind": "title", "durationUs": 1000000, "text": {"content": "White"}
            }]}]
        }]
    }))
    .unwrap();
    assert!((pq_eotf(f64::from(rendered_title_pixel(&project)[0])) - 203.0).abs() < 0.1);

    apply(
        &mut project,
        Command::timeline(
            FIRST_SEQUENCE_ID,
            TimelineEdit::SetGraphicsWhite { nits: 300 },
        ),
    )
    .unwrap();
    let [r, g, b, _] = rendered_title_pixel(&project);
    for channel in [r, g, b] {
        assert!((pq_eotf(f64::from(channel)) - 300.0).abs() < 0.1);
    }
    let plan = frame_plan(&project, 0, (1, 1), false, true).unwrap();
    assert_eq!(plan.output.graphics_white_nits, 300);
    assert!(
        matches!(plan.layers.as_slice(), [layer] if matches!(&layer.input, Input::Text { .. }))
    );
}
