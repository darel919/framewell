use framewell_core::export::call;
use serde_json::json;

#[test]
fn text_digest_is_lowercase_sha256_hex() {
    let digest =
        call(json!({ "op": "sha256Text", "text": "abc" })).expect("the digest is computed");
    assert_eq!(
        digest,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    );
}

#[test]
fn file_digest_of_a_missing_file_is_an_error() {
    let missing = json!({ "op": "sha256File", "path": "/nonexistent/framewell-digest-test" });
    assert!(call(missing).is_err());
}
