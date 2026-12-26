use crate::base64;
use crate::render::{Lut3d, lut_texels};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;

pub fn inspect(text: &str) -> Result<Value, String> {
    let info = Lut3d::cube_info(text).map_err(|error| error.to_string())?;
    let interpretation = if info.declared_domain {
        "declared"
    } else {
        "assumed"
    };
    Ok(json!({
        "digest": digest(text),
        "size": info.size,
        "atlasSize": info.atlas_size,
        "approximated": info.approximated,
        "domainMin": info.domain.min,
        "domainMax": info.domain.max,
        "interpretation": interpretation,
        "interpolation": "trilinear",
    }))
}

pub fn atlas(text: &str) -> Result<Value, String> {
    let fitted = Lut3d::parse_for_atlas(text).map_err(|error| error.to_string())?;
    let texels = lut_texels(&fitted.lut);
    Ok(json!({
        "width": texels.width,
        "height": texels.height,
        "approximated": fitted.approximated,
        "rgba8": base64::encode(&texels.rgba8),
        "rgba16f": base64::encode(&texels.rgba16f),
    }))
}

pub fn check_record(lut_path: &str, text: &str) -> Result<(), &'static str> {
    let record = Path::new(lut_path)
        .parent()
        .and_then(|folder| std::fs::read_to_string(folder.join("lut.json")).ok())
        .ok_or(MISSING_RECORD)?;
    let stored = serde_json::from_str::<Value>(&record)
        .ok()
        .and_then(|value| {
            value
                .get("digest")
                .and_then(Value::as_str)
                .map(str::to_owned)
        });
    match stored {
        Some(stored) if stored == digest(text) => Ok(()),
        _ => Err(CHANGED_RECORD),
    }
}

pub const MISSING_RECORD: &str =
    "A conversion or look LUT has no saved record. Import it again before exporting.";
pub const CHANGED_RECORD: &str = "A conversion or look LUT no longer matches its saved record. Import it again before exporting.";

fn digest(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
