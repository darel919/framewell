use framewell_core::compositor::{Frame, Gamut};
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

struct TitleAndPhoto;

impl FrameSource for TitleAndPhoto {
    fn frame(&self, media: &Media, _: Us) -> Result<Frame, String> {
        if media.id != "photo" {
            return Err("unexpected media in photo test".into());
        }
        Ok(Frame::from_fn(1, 1, |_, _| [0.5, 0.5, 0.5, 1.0]).as_still(Gamut::DisplayP3))
    }

    fn text(&self, _: &TextStyle, _: (usize, usize), _: f32) -> Result<Option<Frame>, String> {
        Ok(Some(Frame::from_fn(1, 1, |_, _| [1.0; 4])))
    }

    fn lut(&self, _: &str) -> Result<Lut3d, String> {
        Err("unexpected LUT in photo test".into())
    }
}

struct P3RedPhoto;

impl FrameSource for P3RedPhoto {
    fn frame(&self, _: &Media, _: Us) -> Result<Frame, String> {
        Ok(Frame::from_fn(1, 1, |_, _| [1.0, 0.0, 0.0, 1.0]).as_still(Gamut::DisplayP3))
    }

    fn text(&self, _: &TextStyle, _: (usize, usize), _: f32) -> Result<Option<Frame>, String> {
        Ok(Some(Frame::from_fn(1, 1, |_, _| [1.0; 4])))
    }

    fn lut(&self, _: &str) -> Result<Lut3d, String> {
        Err("unexpected LUT in P3 title test".into())
    }
}

fn delivered_p3_red_with_title() -> [f32; 4] {
    use framewell_core::model::ColourTransfer;
    use framewell_core::render::fault::{Intent, Session};
    use framewell_core::render::software::render_delivery_observed;
    use serde_json::json;

    let project: Project = serde_json::from_value(json!({
        "media": [{"id": "photo", "uri": "photo.png", "kind": "image"}],
        "sequences": [{
            "id": FIRST_SEQUENCE_ID, "width": 1, "height": 1,
            "colourPolicy": {"intent": "pq"},
            "tracks": [
                {"id": "photo", "clips": [{
                    "id": "photo-clip", "mediaId": "photo", "startUs": 0,
                    "durationUs": 1000000, "sourceInUs": 0
                }]},
                {"id": "title", "clips": [{
                    "id": "title-clip", "kind": "title", "startUs": 0,
                    "durationUs": 1000000, "transform": {"opacity": 0.5},
                    "text": {"content": "W"}
                }]}
            ]
        }]
    }))
    .expect("P3 title project");
    render_delivery_observed(
        &project,
        0,
        (1, 1),
        &P3RedPhoto,
        &mut Session::new(Intent::Export),
        ColourTransfer::Pq,
    )
    .expect("P3 photo and title render")
    .pixel(0, 0)
}

fn pq_code(nits: f64) -> f64 {
    const M1: f64 = 2610.0 / 16384.0;
    const M2: f64 = 2523.0 / 32.0;
    const C1: f64 = 3424.0 / 4096.0;
    const C2: f64 = 2413.0 / 128.0;
    const C3: f64 = 2392.0 / 128.0;
    let power = (nits / 10_000.0).powf(M1);
    ((C1 + C2 * power) / (1.0 + C3 * power)).powf(M2)
}

fn srgb_linear(encoded: f64) -> f64 {
    if encoded <= 0.040_45 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    }
}

fn delivered_pixel(tracks: serde_json::Value) -> [f32; 4] {
    use framewell_core::model::ColourTransfer;
    use framewell_core::render::fault::{Intent, Session};
    use framewell_core::render::software::render_delivery_observed;
    use serde_json::json;

    let project: Project = serde_json::from_value(json!({
        "media": [{"id": "photo", "uri": "photo.png", "kind": "image"}],
        "sequences": [{
            "id": FIRST_SEQUENCE_ID, "width": 1, "height": 1, "colourPolicy": {"intent": "pq"},
            "tracks": tracks
        }]
    }))
    .unwrap();
    render_delivery_observed(
        &project,
        0,
        (1, 1),
        &TitleAndPhoto,
        &mut Session::new(Intent::Export),
        ColourTransfer::Pq,
    )
    .unwrap()
    .pixel(0, 0)
}

#[test]
fn a_title_and_a_display_p3_photo_keep_the_pq_master_in_delivery() {
    use serde_json::json;

    let photo = json!({"id": "p", "clips": [{
        "id": "photo-clip", "mediaId": "photo", "startUs": 0, "durationUs": 1000000, "sourceInUs": 0
    }]});
    let title = json!({"id": "t", "clips": [{
        "id": "title", "kind": "title", "startUs": 0, "durationUs": 1000000, "text": {"content": "W"}
    }]});

    let photo_nits = srgb_linear(0.5) * 203.0;
    let [r, g, b, alpha] = delivered_pixel(json!([photo.clone()]));
    for channel in [r, g, b] {
        assert!((f64::from(channel) - pq_code(photo_nits)).abs() < 2e-3);
    }
    assert!((alpha - 1.0).abs() < 1e-6);

    let [r, g, b, _] = delivered_pixel(json!([photo, title]));
    for channel in [r, g, b] {
        assert!((f64::from(channel) - pq_code(203.0)).abs() < 1e-4);
    }
}

#[test]
fn a_translucent_title_over_a_p3_red_photo_matches_an_independent_pq_target() {
    let p3_to_2020_red = [
        0.753_833_034_361_721_7,
        0.045_743_848_965_358_214,
        -0.001_210_340_354_518_394,
    ];
    let expected_nits = p3_to_2020_red.map(|channel| (channel * 203.0 + 203.0) * 0.5);
    let expected = expected_nits.map(pq_code);
    let [red, green, blue, alpha] = delivered_p3_red_with_title();
    for (actual, target) in [red, green, blue].into_iter().zip(expected) {
        assert!((f64::from(actual) - target).abs() < 2e-4);
    }
    assert!((alpha - 1.0).abs() < 1e-6);
}
