use super::{Basis, analyze_from};
use serde_json::from_str;

fn basis(text: &str) -> Basis {
    from_str(text).expect("auto colour basis parses")
}

#[test]
fn only_a_source_frame_is_analysed_and_own_output_is_refused() {
    let frames = vec![vec![0x0080_8080_u32; 64]];
    assert!(analyze_from(basis(r#"{"origin":"source"}"#), &frames).is_ok());
    assert!(analyze_from(basis(r#"{"origin":"graded"}"#), &frames).is_err());
    assert!(analyze_from(basis(r#"{"origin":"program"}"#), &frames).is_err());
}

#[test]
fn an_hdr_source_is_refused_before_analysis() {
    let frames = vec![vec![0x0080_8080_u32; 64]];
    let pq = basis(r#"{"origin":"source","signal":{"primaries":9,"transfer":16,"matrix":9}}"#);
    assert!(analyze_from(pq, &frames).is_err());
}
