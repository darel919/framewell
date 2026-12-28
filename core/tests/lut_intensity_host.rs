use framewell_core::color::call as color_call;
use framewell_core::compositor::Frame;
use framewell_core::export::call as export_call;
use framewell_core::model::{FIRST_SEQUENCE_ID, Media, Project, Us};
use framewell_core::render::software::{FrameSource, render_preview_at};
use framewell_core::render::{Lut3d, parse_cube};
use framewell_core::store::ProjectStore;
use serde_json::{Value, json};
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};

const SIZE: usize = 4;
const TOLERANCE: f32 = 2e-3;
const LOOK_PATH: &str = "look.cube";
const LOOK: &str =
    "LUT_3D_SIZE 2\n1 0 0\n0 0 0\n1 1 0\n0 1 0\n1 0 0.5\n0 0 0.5\n1 1 0.5\n0 1 0.5\n";

struct LookSource;

impl FrameSource for LookSource {
    fn frame(&self, _media: &Media, _source_time_us: Us) -> Result<Frame, String> {
        Ok(Frame::from_fn(SIZE, SIZE, |_, _| [0.25, 0.5, 0.75, 1.0]))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        if path != LOOK_PATH {
            return Err(format!("no LUT source for {path}"));
        }
        parse_cube(LOOK).map_err(|error| format!("{error:?}"))
    }
}

fn left_half() -> Value {
    json!({"centerX": 0.25, "centerY": 0.5, "width": 0.5, "height": 1.0})
}

fn project(picture_look: Option<f32>, adjustment_look: Option<f32>) -> Project {
    let mut picture = json!({
        "id": "c", "mediaId": "m", "startUs": 0, "durationUs": 1_000_000, "mask": left_half(),
    });
    if let Some(intensity) = picture_look {
        picture["lutPath"] = json!(LOOK_PATH);
        picture["lutIntensity"] = json!(intensity);
    }
    let mut tracks = vec![json!({"id": "v", "kind": "video", "clips": [picture]})];
    if let Some(intensity) = adjustment_look {
        tracks.push(json!({"id": "a", "kind": "video", "clips": [{
            "id": "adj", "kind": "adjustment", "startUs": 0, "durationUs": 1_000_000,
            "lutPath": LOOK_PATH, "lutIntensity": intensity, "mask": left_half(),
        }]}));
    }
    serde_json::from_value(json!({
        "activeSequenceId": FIRST_SEQUENCE_ID,
        "media": [{
            "id": "m", "kind": "video", "uri": "m.mp4", "durationUs": 1_000_000,
                "videoTracks": [{"index": 0, "mime": "video/avc", "width": 4, "height": 4}],
                "selectedVideoTrackIndex": 0,
            "width": SIZE, "height": SIZE,
            "colour": {"standard": "BT709", "transfer": "SDR"},
        }],
        "sequences": [{
            "id": FIRST_SEQUENCE_ID, "width": SIZE, "height": SIZE,
            "colourPolicy": {"intent": "rec709"}, "tracks": tracks,
        }],
    }))
    .expect("test project")
}

fn render(project: &Project) -> Frame {
    render_preview_at(project, 0, (SIZE, SIZE), &LookSource).expect("preview renders")
}

fn max_difference(actual: &Frame, expected: &Frame, columns: Range<usize>) -> f32 {
    let mut largest = 0.0f32;
    for x in columns {
        for y in 0..SIZE {
            for (a, b) in actual.pixel(x, y).into_iter().zip(expected.pixel(x, y)) {
                largest = largest.max((a - b).abs());
            }
        }
    }
    largest
}

fn assert_columns(actual: &Frame, expected: &Frame, columns: Range<usize>, label: &str) {
    let difference = max_difference(actual, expected, columns);
    assert!(difference <= TOLERANCE, "{label}: differs by {difference}");
}

fn assert_midpoint(half: &Frame, zero: &Frame, full: &Frame, columns: Range<usize>) {
    let average = Frame::from_fn(SIZE, SIZE, |x, y| {
        std::array::from_fn::<f32, 4, _>(|i| (zero.pixel(x, y)[i] + full.pixel(x, y)[i]) / 2.0)
    });
    assert_columns(
        half,
        &average,
        columns,
        "50% is the midpoint of 0% and 100%",
    );
}

fn assert_masked_ladder(baseline: &Frame, layer_at: impl Fn(f32) -> Project) {
    let zero = render(&layer_at(0.0));
    let half = render(&layer_at(0.5));
    let full = render(&layer_at(1.0));
    let inside = 0..2;
    let outside = 2..SIZE;
    assert_columns(&zero, baseline, 0..SIZE, "0% is untouched");
    assert_columns(
        &half,
        baseline,
        outside.clone(),
        "50% leaves pixels outside the mask",
    );
    assert_columns(
        &full,
        baseline,
        outside,
        "100% leaves pixels outside the mask",
    );
    assert!(
        max_difference(&full, &zero, inside.clone()) > 0.05,
        "100% does not change pixels inside the mask"
    );
    assert_midpoint(&half, &zero, &full, inside);
}

#[test]
fn look_intensity_on_a_picture_clip_is_linear_inside_the_mask_and_untouched_outside() {
    let baseline = render(&project(None, None));
    assert_masked_ladder(&baseline, |intensity| project(Some(intensity), None));
}

#[test]
fn look_intensity_on_an_adjustment_layer_is_linear_inside_the_mask_and_untouched_outside() {
    let baseline = render(&project(None, None));
    assert_masked_ladder(&baseline, |intensity| project(None, Some(intensity)));
}

#[test]
fn look_intensity_on_a_picture_and_an_adjustment_layer_renders_the_same_after_reopen() {
    let dir = std::env::temp_dir().join(format!("framewell-lut-intensity-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let edited = project(Some(0.5), Some(0.5));
    let before = render(&edited);
    let mut store = ProjectStore::create(&dir, &edited).expect("create project");
    store.save(&edited).expect("save project");
    let (_, reopened, _) = ProjectStore::open(&dir).expect("reopen project");
    let clips = &reopened.sequences[0].tracks;
    assert_eq!(clips[0].clips[0].lut_intensity, 0.5);
    assert_eq!(clips[1].clips[0].lut_intensity, 0.5);
    assert_eq!(
        render(&reopened),
        before,
        "reopened project renders different pixels"
    );
    let _ = fs::remove_dir_all(&dir);
}

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn imported_look(name: &str) -> (Folder, PathBuf) {
    let folder = Folder(std::env::temp_dir().join(format!(
        "framewell-lut-intensity-route-{}-{name}",
        std::process::id()
    )));
    fs::create_dir_all(&folder.0).expect("temporary LUT folder");
    let path = folder.0.join(LOOK_PATH);
    fs::write(&path, LOOK).expect("write LUT");
    let inspected = color_call(json!({"op": "inspectLut", "text": LOOK})).expect("inspect LUT");
    fs::write(
        folder.0.join("lut.json"),
        json!({"digest": inspected["digest"]}).to_string(),
    )
    .expect("write LUT record");
    (folder, path)
}

fn route_request(lut: &Path, intensity: f32) -> Value {
    json!({
        "op": "renderRoute",
        "project": {
            "renderer": "software",
            "activeSequenceId": "main",
            "sequences": [{"id": "main", "colourPolicy": {"intent": "rec709"},
                "tracks": [{"clips": [{"mediaId": "sdr", "lutKind": "look",
                    "lutPath": lut.to_string_lossy().into_owned(), "lutIntensity": intensity}]}]}],
            "media": [{"id": "sdr", "kind": "video", "uri": "sdr.mp4",
                "videoTracks": [{"index": 0, "mime": "video/avc", "width": 4, "height": 4}],
                "selectedVideoTrackIndex": 0,
                "colour": {"standard": "BT709", "transfer": "SDR"},
                "colourEvidence": {"codec": [{"signal": {
                    "primaries": 1, "transfer": 1, "matrix": 1, "fullRange": false
                }}]}}]
        },
        "preset": {
            "id": "generic", "videoMime": "video/hevc", "videoBitrate": 12_000_000,
            "frameRate": {"num": 30, "den": 1}, "hdr": false, "shortEdge": 1080
        },
        "audioOnly": false,
        "software": false,
        "encoders": [{"name": "hardware", "formats": [19, 21, 54], "profiles": [1, 2]}]
    })
}

#[test]
fn look_intensity_at_0_50_and_100_percent_is_not_held_by_the_delivery_preset() {
    let (_folder, lut) = imported_look("steps");
    for intensity in [0.0, 0.5, 1.0] {
        let route = export_call(route_request(&lut, intensity)).expect("route");
        assert_eq!(
            route["unavailable"], false,
            "held at {intensity}: {}",
            route["problem"]
        );
        assert!(
            route["problem"].is_null(),
            "problem at {intensity}: {}",
            route["problem"]
        );
    }
}
