mod golden;

use framewell_core::compositor::Frame;
use framewell_core::render::golden::block::{self, BLOCK};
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
fn export_block_centres_recover_each_reference_pixel() {
    let source = Frame::from_fn(4, 4, |x, y| {
        [x as f32 / 3.0, y as f32 / 3.0, (x * y) as f32 / 9.0, 1.0]
    });
    let enlarged = block::upscale(&source);
    let disturbed = Frame::from_fn(enlarged.width(), enlarged.height(), |x, y| {
        if x % BLOCK == 0 || y % BLOCK == 0 {
            [1.0, 0.0, 0.0, 1.0]
        } else {
            enlarged.pixel(x, y)
        }
    });
    assert_eq!(block::sample_centres(&disturbed, (4, 4)), Ok(source));
}

#[test]
fn export_rejects_decoded_frames_of_another_size() {
    let source = Frame::from_fn(4, 4, |_, _| [0.5, 0.5, 0.5, 1.0]);
    assert!(block::sample_centres(&source, (4, 4)).is_err());
}
