use super::identity;
use super::manifest::{self, Manifest, VERSION};
use super::report::FileReport;
use super::signal::{Class, classify};
use crate::model::ColourTags;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Cause {
    NoVideo,
    HdrCoded,
    Untagged,
    UnknownSignal,
    Contradictory,
    Unverified,
    BakedUnknown,
    Unreadable,
    FutureVersion,
    MatrixChanged,
    SourceChanged,
    IdentityChanged,
    FileChanged,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum Verdict {
    Reuse,
    Migrate { manifest: Manifest },
    Regenerate { cause: Cause },
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Query {
    pub probe: Option<Box<FileReport>>,
    pub file_bytes: u64,
    pub fingerprint: String,
    pub source: Option<ColourTags>,
    pub manifest: Option<String>,
}

pub fn judge(query: &Query) -> Verdict {
    match query.probe.as_deref() {
        Some(report) => judge_report(query, report),
        None => regenerate(Cause::NoVideo),
    }
}

fn judge_report(query: &Query, report: &FileReport) -> Verdict {
    let Some(video) = report.video() else {
        return regenerate(Cause::NoVideo);
    };
    if video.colour_conflict {
        return regenerate(Cause::Contradictory);
    }
    match classify(video.signal()) {
        Class::Sdr if !video.bitstream_complete || video.bit_depth() != Some(8) => {
            regenerate(Cause::Unverified)
        }
        Class::Sdr => judge_sdr(query, report),
        Class::Hdr => regenerate(Cause::HdrCoded),
        Class::Untagged => regenerate(Cause::Untagged),
        Class::Unknown => regenerate(Cause::UnknownSignal),
    }
}

fn judge_sdr(query: &Query, report: &FileReport) -> Verdict {
    let baked = identity::baked_for(query.source);
    if query.source.is_some() && baked == identity::UNKNOWN {
        return regenerate(Cause::BakedUnknown);
    }
    match query.manifest.as_deref() {
        None if identity::known_sdr(query.source) => migrate(query, report),
        None => regenerate(Cause::BakedUnknown),
        Some(text) => judge_recorded(query, report, text, baked),
    }
}

fn judge_recorded(query: &Query, report: &FileReport, text: &str, baked: &str) -> Verdict {
    let Ok(recorded) = serde_json::from_str::<Value>(text) else {
        return regenerate(Cause::Unreadable);
    };
    let Some(version) = recorded.get("version").and_then(Value::as_u64) else {
        return regenerate(Cause::Unreadable);
    };
    if version > u64::from(VERSION) {
        return regenerate(Cause::FutureVersion);
    }
    let Ok(manifest) = serde_json::from_value::<Manifest>(recorded) else {
        return regenerate(Cause::Unreadable);
    };
    match mismatch(query, report, &manifest, baked) {
        Some(cause) => regenerate(cause),
        None if version < u64::from(VERSION) => migrate(query, report),
        None => Verdict::Reuse,
    }
}

fn mismatch(query: &Query, report: &FileReport, manifest: &Manifest, baked: &str) -> Option<Cause> {
    if manifest.source_fingerprint != query.fingerprint {
        Some(Cause::SourceChanged)
    } else if !matches!(
        manifest.baked.as_str(),
        identity::SDR_PASS | identity::HDR_TO_SDR
    ) {
        Some(Cause::BakedUnknown)
    } else if baked != identity::UNKNOWN && manifest.baked != baked {
        Some(Cause::IdentityChanged)
    } else if manifest.file_bytes != query.file_bytes {
        Some(Cause::FileChanged)
    } else if manifest.version >= VERSION
        && report
            .signal()
            .is_some_and(|signal| manifest.signal.matrix != signal.matrix)
    {
        Some(Cause::MatrixChanged)
    } else if !facts_match(manifest, report) {
        Some(Cause::FileChanged)
    } else {
        None
    }
}

fn facts_match(manifest: &Manifest, report: &FileReport) -> bool {
    let same_codec = report.video().is_some_and(|video| {
        video.mime == manifest.mime
            && video.profile == manifest.profile
            && manifest.bit_depth == video.bit_depth()
    });
    same_codec
        && report.width == manifest.width
        && report.height == manifest.height
        && report.duration_us == manifest.duration_us
        && report.signal().is_some_and(|signal| {
            manifest.signal.standard == signal.standard
                && manifest.signal.transfer == signal.transfer
                && manifest.signal.range == signal.range
                && (manifest.version < VERSION || manifest.signal.matrix == signal.matrix)
        })
}

fn migrate(query: &Query, report: &FileReport) -> Verdict {
    match manifest::record(report, query.file_bytes, &query.fingerprint, query.source) {
        Ok(manifest) => Verdict::Migrate { manifest },
        Err(_) => regenerate(Cause::Unreadable),
    }
}

const fn regenerate(cause: Cause) -> Verdict {
    Verdict::Regenerate { cause }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::proxy::manifest;
    use crate::media::proxy::report::FileReport;
    use crate::model::{ColourStandard, ColourTags, ColourTransfer};
    use serde_json::json;

    #[test]
    fn a_current_sdr_proxy_without_a_matrix_tag_remains_verified() {
        let report: FileReport = serde_json::from_value(json!({
            "durationUs": 10_000_000,
            "width": 1280,
            "height": 720,
            "hasAudio": true,
            "audioMime": "audio/mp4a-latm",
            "frameRate": {"num": 30, "den": 1},
            "video": {
                "mime": "video/avc",
                "profile": 8,
                "colourStandard": 1,
                "colourTransfer": 3,
                "colourRange": 2,
                "colourMatrix": null,
                "colourConflict": false,
                "bitstreamComplete": true,
                "rotation": 0,
                "firstUs": 0
            }
        }))
        .expect("proxy report parses");
        let source = Some(ColourTags {
            standard: ColourStandard::Bt2020,
            transfer: ColourTransfer::Pq,
        });
        let recorded = manifest::record(&report, 4096, "source-fingerprint", source)
            .expect("verified SDR proxy records without a matrix tag");
        let verdict = judge(&Query {
            probe: Some(Box::new(report)),
            file_bytes: 4096,
            fingerprint: "source-fingerprint".into(),
            source,
            manifest: Some(serde_json::to_string(&recorded).expect("manifest serializes")),
        });
        assert_eq!(verdict, Verdict::Reuse);
    }
}
