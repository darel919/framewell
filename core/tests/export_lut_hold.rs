use framewell_core::color::call as color_call;
use framewell_core::export::call;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const LOOK: &str = "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
const CHANGED: &str = "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n0.5 1 1\n";

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn imported_lut(name: &str) -> (Folder, PathBuf) {
    let folder = Folder(
        std::env::temp_dir().join(format!("framewell-lut-hold-{}-{name}", std::process::id())),
    );
    std::fs::create_dir_all(&folder.0).expect("temporary LUT folder");
    let path = folder.0.join("look.cube");
    std::fs::write(&path, LOOK).expect("write LUT");
    let inspected = color_call(json!({"op": "inspectLut", "text": LOOK})).expect("inspect LUT");
    let record = json!({"digest": inspected["digest"]}).to_string();
    std::fs::write(folder.0.join("lut.json"), record).expect("write LUT record");
    (folder, path)
}

fn request(lut: &Path) -> Value {
    json!({
        "op": "renderRoute",
        "project": {
            "renderer": "software",
            "activeSequenceId": "main",
            "sequences": [{"id": "main", "colourPolicy": {"intent": "rec709"},
                "tracks": [{"clips": [{"mediaId": "sdr", "lutKind": "conversion",
                    "lutPath": lut.to_string_lossy().into_owned()}]}]}],
            "media": [{"id": "sdr", "kind": "video", "uri": "sdr.mp4",
                "videoTracks": [{"index": 0, "mime": "video/avc", "width": 64, "height": 64}],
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

fn problem_of(lut: &Path) -> Value {
    let route = call(request(lut)).expect("route");
    assert_eq!(route["unavailable"], !route["problem"].is_null());
    if route["unavailable"] == true {
        assert_eq!(route["problemCode"], "lutRecordInvalid");
        assert_eq!(route["problem"]["field"], "lutRecord");
        assert_eq!(route["problem"]["recovery"], "reviseSource");
    }
    route["problem"]["reason"].clone()
}

#[test]
fn a_route_accepted_at_admission_holds_when_its_conversion_lut_changes_and_recovers_when_restored()
{
    let (folder, lut) = imported_lut("changes");
    assert_eq!(problem_of(&lut), Value::Null);

    std::fs::write(&lut, CHANGED).expect("replace LUT at its path");
    assert_eq!(problem_of(&lut), "mismatch");

    std::fs::write(&lut, LOOK).expect("restore LUT");
    assert_eq!(problem_of(&lut), Value::Null);

    let moved = folder.0.join("moved.cube");
    std::fs::rename(&lut, &moved).expect("rename LUT away");
    assert_eq!(problem_of(&lut), "failed");

    std::fs::rename(&moved, &lut).expect("rename LUT back");
    assert_eq!(problem_of(&lut), Value::Null);

    std::fs::remove_file(folder.0.join("lut.json")).expect("remove LUT record");
    assert_eq!(problem_of(&lut), "missing");
}
