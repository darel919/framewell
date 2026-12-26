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
