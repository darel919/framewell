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
