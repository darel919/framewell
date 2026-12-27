use serde_json::{Value, json};
use std::path::Path;

const NAME: &str = "selfie_segmenter.tflite";
const URL: &str = "https://storage.googleapis.com/mediapipe-models/image_segmenter/selfie_segmenter/float16/1/selfie_segmenter.tflite";
const BYTES: u64 = 249_537;
pub(super) const SHA256: &str = "191ac9529ae506ee0beefa6b2c945a172dab9d07d1e802a290a4e4038226658b";

pub(super) fn status(directory: &Path) -> Value {
    json!({
        "name": NAME,
        "url": URL,
        "bytes": BYTES,
        "ready": verify(&directory.join(NAME)).is_ok(),
    })
}

pub(super) fn verify(path: &Path) -> Result<(), String> {
    let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    use std::io::Read;
    if file.metadata().map_err(|error| error.to_string())?.len() == BYTES
        && crate::export::digest::of_reader(file.take(BYTES + 1))? == SHA256
    {
        Ok(())
    } else {
        Err("The background matting model failed verification.".into())
    }
}
