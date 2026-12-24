use framewell_core::model::Project;
use serde_json::Value;

const GOLDEN: &str = include_str!("fixtures/golden_project.json");

#[test]
fn golden_project_decodes_and_encodes_without_drift() {
    let project: Project = serde_json::from_str(GOLDEN).expect("golden project decodes");
    let text = serde_json::to_string(&project).expect("golden project encodes");
    let encoded: Value = serde_json::from_str(&text).expect("encoded project is JSON");
    let expected: Value = serde_json::from_str(GOLDEN).expect("golden fixture is JSON");
    assert_eq!(encoded, expected);
}
