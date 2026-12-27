use super::plan::prepare;
use super::tap::Tap;
use crate::model::Project;
use serde_json::json;

const IDENTITY: &str = "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
const BLUE: &str = "LUT_3D_SIZE 2\n0 0 1\n0 0 1\n0 0 1\n0 0 1\n0 0 1\n0 0 1\n0 0 1\n0 0 1\n";

fn project(lut_path: &str) -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [],
        "sequences": [{
            "id": "seq", "name": "Main", "fpsNum": 30, "fpsDen": 1, "width": 1920, "height": 1080,
            "colourPolicy": {"intent": "rec709"},
            "tracks": [{"id": "v1", "kind": "video", "clips": [{
                "id": "c1", "kind": "adjustment", "startUs": 0, "durationUs": 1_000_000,
                "sourceInUs": 0, "lutPath": lut_path,
            }]}],
        }],
    }))
    .expect("scope fixture")
}

fn identity_key(lut_path: &str) -> String {
    prepare(&project(lut_path), Tap::Program, None, 0)
        .expect("scope prepares")
        .identity
        .key()
}

#[test]
fn a_lut_replaced_at_the_same_path_changes_the_scope_identity() {
    let path =
        std::env::temp_dir().join(format!("framewell-scope-lut-{}.cube", std::process::id()));
    let path_text = path.to_str().expect("UTF-8 temporary path").to_owned();
    std::fs::write(&path, IDENTITY).expect("write the LUT");
    let original = identity_key(&path_text);
    std::fs::write(&path, BLUE).expect("replace the LUT at the same path");
    let replaced = identity_key(&path_text);
    std::fs::write(&path, IDENTITY).expect("restore the LUT");
    let restored = identity_key(&path_text);
    let _ = std::fs::remove_file(&path);
    assert_ne!(original, replaced);
    assert_eq!(original, restored);
}

#[test]
fn sequence_taps_carry_a_derived_key_that_separates_program_from_simulation() {
    let path = std::env::temp_dir().join(format!(
        "framewell-scope-derived-{}.cube",
        std::process::id()
    ));
    let path_text = path.to_str().expect("UTF-8 temporary path").to_owned();
    std::fs::write(&path, IDENTITY).expect("write the LUT");
    let derived = |tap| {
        prepare(&project(&path_text), tap, None, 0)
            .expect("scope prepares")
            .identity
            .derived
    };
    let program = derived(Tap::Program);
    let simulation = derived(Tap::Simulation);
    let _ = std::fs::remove_file(&path);
    assert!(program.is_some());
    assert_ne!(program, simulation);
}

fn proxy_project(proxy_path: &str) -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [{
            "id": "m1", "uri": "file:///m1.mp4", "kind": "video", "width": 1920, "height": 1080,
            "offline": true, "proxyPath": proxy_path,
        }],
        "sequences": [{
            "id": "seq", "name": "Main", "fpsNum": 30, "fpsDen": 1, "width": 1920, "height": 1080,
            "colourPolicy": {"intent": "rec709"},
            "tracks": [{"id": "v1", "kind": "video", "clips": [{
                "id": "c1", "mediaId": "m1", "startUs": 0, "durationUs": 1_000_000, "sourceInUs": 0,
            }]}],
        }],
    }))
    .expect("proxy scope fixture")
}

#[test]
fn a_proxy_replaced_at_the_same_path_changes_the_scope_identity() {
    let path =
        std::env::temp_dir().join(format!("framewell-scope-proxy-{}.mp4", std::process::id()));
    let path_text = path.to_str().expect("UTF-8 temporary path").to_owned();
    let identity = |project: &Project| {
        prepare(project, Tap::Program, None, 0)
            .expect("scope prepares")
            .identity
            .key()
    };
    std::fs::write(&path, b"first proxy").expect("write the proxy");
    let first = identity(&proxy_project(&path_text));
    std::fs::write(&path, b"replacement proxy with more bytes").expect("replace the proxy");
    let replaced = identity(&proxy_project(&path_text));
    let _ = std::fs::remove_file(&path);
    assert_ne!(first, replaced);
}
