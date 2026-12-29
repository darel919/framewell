use framewell_core::diagnostics::call;
use serde_json::json;

fn redact(text: &str) -> String {
    call(json!({ "op": "redact", "text": text }))
        .expect("the redaction request is well formed")
        .as_str()
        .expect("the answer is redacted text")
        .to_owned()
}

#[test]
fn paths_with_spaces_are_redacted_without_leaving_fragments() {
    assert_eq!(
        redact("Could not open /storage/emulated/0/My Videos/clip one.mp4 now"),
        "Could not open <path> now",
    );
}

#[test]
fn deep_paths_without_extension_are_redacted() {
    assert_eq!(
        redact("cache /data/user/0/app.framewell/files/diagnostics/logs"),
        "cache <path>",
    );
}

#[test]
fn content_and_file_uris_are_redacted() {
    assert_eq!(
        redact("content://media/external/video/media/42 failed, file:///sdcard/a.mp4"),
        "<content-uri> failed, <file-uri>",
    );
}

#[test]
fn credential_values_are_redacted_and_their_keys_kept() {
    assert_eq!(
        redact("password: hunter2 token=abc123"),
        "password: <redacted> token=<redacted>",
    );
}

#[test]
fn bearer_and_web_tokens_are_removed() {
    let redacted =
        redact("Authorization: Bearer abc.def session eyJhbGciOi.eyJzdWIiOi.c2lnbmF0dXJl");
    assert!(!redacted.contains("abc.def"));
    assert!(!redacted.contains("c2lnbmF0dXJl"));
}

#[test]
fn quoted_content_is_redacted() {
    assert_eq!(
        redact("Unknown cue \"Meet me at noon\" in track"),
        "Unknown cue \"<text>\" in track",
    );
}

#[test]
fn extensionless_multi_word_storage_paths_are_redacted_in_full() {
    assert_eq!(
        redact("Could not open /storage/emulated/0/My Videos/clip one. Retrying in 5 s"),
        "Could not open <path>. Retrying in 5 s",
    );
}

#[test]
fn storage_document_ids_are_redacted_and_ordinary_colon_text_is_kept() {
    assert_eq!(
        redact("Clip primary:DCIM/Camera roll/x.mov failed"),
        "Clip <path> failed",
    );
    assert_eq!(redact("Track primary: 2 ready"), "Track primary: 2 ready");
}

#[test]
fn ordinary_diagnostic_text_is_unchanged() {
    assert_eq!(redact("Export finished in 12 s"), "Export finished in 12 s");
    assert_eq!(redact("Frame 12/24 rendered"), "Frame 12/24 rendered");
}

#[test]
fn reports_also_redact_relative_paths_and_keep_plain_text() {
    let report = "Proxy /storage/emulated/0/DCIM/clip one.mp4 queued\n\
                  Export from content://media/external/video/media/42 paused, cache clips/intro.mp4";

    let redacted = call(json!({ "op": "redactReport", "text": report }))
        .expect("the redaction request is well formed");

    assert_eq!(
        redacted,
        "Proxy <path> queued\nExport from <content-uri> paused, cache <path>",
    );
}
