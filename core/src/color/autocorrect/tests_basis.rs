use super::{Basis, analyze_from};
use serde_json::from_str;

fn basis(text: &str) -> Basis {
    from_str(text).expect("auto colour basis parses")
}

#[test]
fn only_a_source_frame_is_analysed_and_own_output_is_refused() {
    let frames = vec![vec![0x0080_8080_u32; 64]];
    let qualified = |origin| {
        serde_json::from_value(serde_json::json!({
            "origin": origin,
            "signal": {"primaries": 1, "transfer": 1, "matrix": 1},
        }))
        .expect("qualified Rec.709 basis parses")
    };
    assert!(analyze_from(qualified("source"), &frames).is_ok());
    assert!(analyze_from(qualified("graded"), &frames).is_err());
    assert!(analyze_from(qualified("program"), &frames).is_err());
}

#[test]
fn an_hdr_source_is_refused_before_analysis() {
    let frames = vec![vec![0x0080_8080_u32; 64]];
    let pq = basis(r#"{"origin":"source","signal":{"primaries":9,"transfer":16,"matrix":9}}"#);
    assert!(analyze_from(pq, &frames).is_err());
}

#[test]
fn an_unresolved_or_unsupported_source_is_refused_before_analysis() {
    let frames = vec![vec![0x0080_8080_u32; 64]];
    let unresolved = basis(r#"{"origin":"source"}"#);
    let unknown_transfer =
        basis(r#"{"origin":"source","signal":{"primaries":1,"transfer":2,"matrix":1}}"#);
    let wrong_matrix =
        basis(r#"{"origin":"source","signal":{"primaries":1,"transfer":1,"matrix":6}}"#);

    assert!(analyze_from(unresolved, &frames).is_err());
    assert!(analyze_from(unknown_transfer, &frames).is_err());
    assert!(analyze_from(wrong_matrix, &frames).is_err());
}
