use crate::base64;
use crate::model::{LutColourSpace, LutKind};
use crate::render::{AtlasLayout, Lut3d, LutError, Tiling, lut_texels, parse_cube, plan_atlas};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;

pub fn inspect(text: &str, space: LutColourSpace, stage: LutKind) -> Result<Value, String> {
    let info = Lut3d::cube_info(text).map_err(|error| rejection_code(&error))?;
    let gamut = match space {
        LutColourSpace::Rec709 => "rec709",
        LutColourSpace::Pq | LutColourSpace::Hlg => "rec2020",
    };
    Ok(json!({
        "digest": digest(text),
        "size": info.size,
        "atlasSize": info.size,
        "atlasPrecision": info.atlas_precision,
        "approximated": false,
        "domainMin": info.domain.min,
        "domainMax": info.domain.max,
        "interpretation": "assumed",
        "interpolation": "trilinear",
        "inputGamut": gamut,
        "outputGamut": gamut,
        "transfer": space,
        "intensity": 1.0,
        "processingStage": stage,
    }))
}

fn rejection_code(error: &LutError) -> &'static str {
    match error {
        LutError::TooLarge { .. } => "lut.tooLarge",
        LutError::MissingSize | LutError::Malformed { .. } | LutError::EntryCount { .. } => {
            "lut.malformed"
        }
        LutError::SizeOutOfRange { .. } => "lut.size",
        LutError::UnsupportedKeyword { .. } | LutError::OneDimensional { .. } => {
            "lut.unsupportedFormat"
        }
        LutError::DegenerateDomain => "lut.domain",
        LutError::NonFinite { .. } => "lut.nonFinite",
    }
}

pub fn atlas(text: &str) -> Result<Value, String> {
    atlas_for_limit(text, None)
}

pub fn atlas_for_limit(text: &str, limit: Option<usize>) -> Result<Value, String> {
    let lut = parse_cube(text).map_err(|_| "lut.invalid")?;
    if lut.rgb.iter().any(|value| value.abs() > 65_504.0) {
        return Err("lut.invalid".into());
    }
    match limit {
        None => Ok(tiled_atlas(&lut, Tiling::of(lut.size))),
        Some(limit) => match plan_atlas(lut.size, limit).map_err(|reason| reason.to_string())? {
            AtlasLayout::Tiled(tiling) => Ok(tiled_atlas(&lut, tiling)),
            AtlasLayout::Banked { width, .. } => banked_atlas(&lut, width),
        },
    }
}

fn tiled_atlas(lut: &Lut3d, tiling: Tiling) -> Value {
    let mut atlas = json!({
        "size": tiling.size,
        "columns": tiling.columns,
        "domainMin": lut.domain.min,
        "domainMax": lut.domain.max,
    });
    if let (Some(fields), Some(packed)) = (
        atlas.as_object_mut(),
        texels_json(&lut_texels(lut)).as_object(),
    ) {
        fields.extend(packed.clone());
    }
    atlas
}

fn banked_atlas(lut: &Lut3d, width: usize) -> Result<Value, String> {
    let pages = crate::render::lut_texture_banks(lut, width)?;
    Ok(json!({
        "size": lut.size,
        "columns": 0,
        "bankCapacity": width * width,
        "domainMin": lut.domain.min,
        "domainMax": lut.domain.max,
        "pages": pages.iter().map(texels_json).collect::<Vec<_>>(),
    }))
}

fn texels_json(texels: &crate::render::Texels) -> Value {
    json!({
        "width": texels.width,
        "height": texels.height,
        "rgba8": base64::encode(&texels.rgba8),
        "rgba16f": base64::encode(&texels.rgba16f),
    })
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

pub fn stored_atlas_is_eight_bit(lut_path: &str) -> bool {
    Path::new(lut_path)
        .parent()
        .and_then(|folder| std::fs::read_to_string(folder.join("lut.json")).ok())
        .and_then(|record| serde_json::from_str::<Value>(&record).ok())
        .is_some_and(|record| record["atlasPrecision"] == EIGHT_BIT_ATLAS_PRECISION)
}

const EIGHT_BIT_ATLAS_PRECISION: &str = "rgba8";

pub const MISSING_RECORD: &str =
    "A conversion or look LUT has no saved record. Import it again before exporting.";
pub const CHANGED_RECORD: &str = "A conversion or look LUT no longer matches its saved record. Import it again before exporting.";

fn digest(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGINAL: &str =
        "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
    const DECLARED: &str = "DOMAIN_MIN -1 0 0.25\nDOMAIN_MAX 2 1 0.75\nLUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";
    const REPLACED: &str =
        "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n0.5 1 1\n";

    fn cube_text(size: usize) -> String {
        let mut text = format!("LUT_3D_SIZE {size}\n");
        let edge = (size - 1) as f32;
        for blue in 0..size {
            for green in 0..size {
                for red in 0..size {
                    text.push_str(&format!(
                        "{} {} {}\n",
                        red as f32 / edge,
                        green as f32 / edge,
                        blue as f32 / edge
                    ));
                }
            }
        }
        text
    }

    #[test]
    fn a_lut_replaced_at_its_path_stops_matching_the_saved_record() {
        let folder =
            std::env::temp_dir().join(format!("framewell-lut-record-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("temporary LUT folder");
        let path = folder.join("look.cube");
        let record = folder.join("lut.json");
        let path_text = path.to_string_lossy().into_owned();
        std::fs::write(&path, ORIGINAL).expect("write original LUT");
        std::fs::write(&record, json!({ "digest": digest(ORIGINAL) }).to_string())
            .expect("write record");
        assert_eq!(check_record(&path_text, ORIGINAL), Ok(()));
        std::fs::write(&path, REPLACED).expect("replace LUT at the same path");
        assert_eq!(check_record(&path_text, REPLACED), Err(CHANGED_RECORD));
        std::fs::remove_file(&record).expect("remove record");
        assert_eq!(check_record(&path_text, REPLACED), Err(MISSING_RECORD));
        std::fs::remove_dir_all(&folder).expect("remove temporary LUT folder");
    }

    #[test]
    fn a_record_preserves_the_declared_domain_and_inspection_metadata() {
        let record = crate::color::call(json!({
            "op": "inspectLut",
            "text": DECLARED,
            "space": "pq",
            "stage": "conversion",
        }))
        .expect("inspects a valid LUT");
        assert_eq!(record["digest"], json!(digest(DECLARED)));
        assert_eq!(record["size"], json!(2));
        assert_eq!(record["atlasSize"], json!(2));
        assert_eq!(record["atlasPrecision"], json!("float32"));
        assert_eq!(record["approximated"], json!(false));
        assert_eq!(record["domainMin"], json!([-1.0, 0.0, 0.25]));
        assert_eq!(record["domainMax"], json!([2.0, 1.0, 0.75]));
        assert_eq!(record["interpretation"], json!("assumed"));
        assert_eq!(record["interpolation"], json!("trilinear"));
        assert_eq!(record["intensity"], json!(1.0));
        assert_eq!(record["transfer"], json!("pq"));
        assert_eq!(record["inputGamut"], json!("rec2020"));
        assert_eq!(record["outputGamut"], json!("rec2020"));
        assert_eq!(record["processingStage"], json!("conversion"));
    }

    #[test]
    fn a_cube_with_an_oversized_tiled_atlas_uses_compatible_float_banks() {
        let atlas = crate::color::call(json!({
            "op": "lutAtlas",
            "text": cube_text(17),
            "limit": 32,
        }))
        .expect("banked LUT atlas");
        assert_eq!(atlas["size"], json!(17));
        assert_eq!(atlas["columns"], json!(0));
        assert_eq!(atlas["bankCapacity"], json!(32 * 32));
        let pages = atlas["pages"].as_array().expect("texture banks");
        assert_eq!(pages.len(), 5);
        for page in &pages[..4] {
            assert_eq!(page["width"], json!(32));
            assert_eq!(page["height"], json!(32));
            assert!(
                page["rgba16f"]
                    .as_str()
                    .is_some_and(|bytes| !bytes.is_empty())
            );
        }
        assert_eq!(pages[4]["width"], json!(32));
        assert_eq!(pages[4]["height"], json!(26));
        assert!(
            pages[4]["rgba16f"]
                .as_str()
                .is_some_and(|bytes| !bytes.is_empty())
        );
    }

    #[test]
    fn numeric_domain_bounds_do_not_claim_a_declared_signal_space() {
        let text = format!("DOMAIN_MIN -1 0 0.25\nDOMAIN_MAX 2 1 0.75\n{ORIGINAL}");
        let record = inspect(&text, LutColourSpace::Hlg, LutKind::Look)
            .expect("inspects a valid LUT with numeric input bounds");
        assert_eq!(record["interpretation"], json!("assumed"));
        assert_eq!(record["transfer"], json!("hlg"));
    }

    #[test]
    fn invalid_lut_contents_return_a_localizable_error_code() {
        assert_eq!(
            inspect("LUT_3D_SIZE 2", LutColourSpace::Rec709, LutKind::Look),
            Err("lut.malformed".into())
        );
        let non_finite =
            "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\nnan 1 1\n";
        assert_eq!(
            inspect(non_finite, LutColourSpace::Rec709, LutKind::Look),
            Err("lut.nonFinite".into())
        );
        assert_eq!(
            inspect(
                "LUT_1D_SIZE 2\n0 0 0\n1 1 1\n",
                LutColourSpace::Rec709,
                LutKind::Look
            ),
            Err("lut.unsupportedFormat".into())
        );
    }

    #[test]
    fn the_media3_atlas_carries_the_per_channel_cube_domain() {
        let text = format!("DOMAIN_MIN -1 0 0.25\nDOMAIN_MAX 2 1 0.75\n{ORIGINAL}");
        let atlas = atlas(&text).expect("declared cube domain");
        assert_eq!(atlas["domainMin"], json!([-1.0, 0.0, 0.25]));
        assert_eq!(atlas["domainMax"], json!([2.0, 1.0, 0.75]));
        assert_eq!(
            atlas["rgba16f"],
            self::atlas(ORIGINAL).expect("unit domain")["rgba16f"]
        );
    }
}
