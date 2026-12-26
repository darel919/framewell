mod golden;

use std::collections::HashSet;

#[test]
fn analytic_expectations_hold_for_every_case() {
    let cases = golden::cases();
    let names: HashSet<&str> = cases.iter().map(|case| case.name).collect();
    assert_eq!(names.len(), cases.len(), "golden case names must be unique");
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|case| golden::check_probes(case).err())
        .collect();
    let report = failures.join("\n");
    assert!(failures.is_empty(), "{report}");
}

#[test]
fn stored_references_match_every_case() {
    let regenerate = golden::regenerate_requested();
    let failures: Vec<String> = golden::cases()
        .iter()
        .filter_map(|case| golden::check_stored(case, regenerate).err())
        .collect();
    let report = failures.join("\n");
    assert!(failures.is_empty(), "{report}");
}

#[test]
#[ignore = "requires real renderer and decoded export captures"]
fn captured_frames_match_every_reference() {
    let root = std::env::var_os("FRAMEWELL_GOLDEN_CAPTURE_DIR")
        .expect("set FRAMEWELL_GOLDEN_CAPTURE_DIR to the capture directory");
    let root = std::path::Path::new(&root);
    let cases = golden::cases();
    let mut failures = Vec::new();
    for backend in ["software", "gles", "vulkan"] {
        for kind in ["preview", "export"] {
            for case in &cases {
                let path = root
                    .join(backend)
                    .join(kind)
                    .join(format!("{}.rgba", case.name));
                if let Err(error) = golden::check_capture(case, &path) {
                    failures.push(error);
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn engine_capture_comparator_covers_the_fixture_catalogue() {
    let cases = golden::cases();
    let names: HashSet<_> = framewell_core::render::golden::names().collect();
    assert_eq!(names, cases.iter().map(|case| case.name).collect());
    for case in cases {
        let mut pixels = Vec::new();
        for y in 0..case.frame.height() {
            for x in 0..case.frame.width() {
                pixels.extend(
                    case.frame
                        .pixel(x, y)
                        .map(|value| (value.clamp(0.0, 1.0) * 255.0).round() as u8),
                );
            }
        }
        assert!(
            framewell_core::render::golden::compare(case.name, &pixels).is_ok(),
            "{}",
            case.name
        );
        assert!(framewell_core::render::golden::compare(case.name, &pixels[1..]).is_err());
    }
}

#[test]
fn export_model_keeps_flat_colour_and_rejects_partial_blocks() {
    let flat = [[200, 100, 50, 255]; 16];
    let projected = framewell_core::render::golden::yuv420::project(4, &flat)
        .expect("a 4 by 4 frame splits into whole 2 by 2 blocks");
    for pixel in projected {
        for (channel, expected) in pixel.iter().zip([200, 100, 50]) {
            assert!(channel.abs_diff(expected) <= 1, "{pixel:?}");
        }
    }
    assert!(framewell_core::render::golden::yuv420::project(3, &flat[..12]).is_none());
}
