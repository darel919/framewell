use crate::model::{ColourTransfer, Media, Project};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Query {
    pub project: Box<Project>,
    #[serde(default)]
    pub mimes: Vec<MimeReport>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MimeReport {
    pub mime: String,
    pub decoders: Vec<DecoderReport>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecoderReport {
    pub hardware: bool,
    pub ten_bit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    NotNeeded,
    HardwareTenBit,
    Unprobed,
    NoHardwareTenBit,
}

pub fn verdict(query: &Query) -> Verdict {
    timeline_media(&query.project)
        .into_iter()
        .filter(|media| is_hdr(media))
        .map(|media| media_verdict(media, &query.mimes))
        .max()
        .unwrap_or(Verdict::NotNeeded)
}

fn timeline_media(project: &Project) -> Vec<&Media> {
    let Some(sequence) = project.sequence(&project.active_sequence_id) else {
        return Vec::new();
    };
    sequence
        .tracks
        .iter()
        .flat_map(|track| track.clips.iter())
        .filter(|clip| clip.enabled)
        .filter_map(|clip| clip.media_id.as_deref())
        .filter_map(|id| project.media.iter().find(|media| media.id == id))
        .collect()
}

fn is_hdr(media: &Media) -> bool {
    media
        .colour
        .as_ref()
        .is_some_and(|tags| matches!(tags.transfer, ColourTransfer::Pq | ColourTransfer::Hlg))
}

fn media_verdict(media: &Media, mimes: &[MimeReport]) -> Verdict {
    let Some(mime) = media
        .colour_evidence
        .as_ref()
        .and_then(|evidence| evidence.mime.as_deref())
    else {
        return Verdict::Unprobed;
    };
    let Some(report) = mimes.iter().find(|report| report.mime == mime) else {
        return Verdict::Unprobed;
    };
    if report
        .decoders
        .iter()
        .any(|decoder| decoder.hardware && decoder.ten_bit)
    {
        Verdict::HardwareTenBit
    } else {
        Verdict::NoHardwareTenBit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn query(transfer: &str, mimes: serde_json::Value) -> Query {
        serde_json::from_value(json!({
            "project": {
                "activeSequenceId": "main",
                "media": [{
                    "id": "m", "kind": "video", "uri": "m.mp4", "durationUs": 1_000_000,
                    "width": 64, "height": 64,
                    "colour": {"standard": "BT2020", "transfer": transfer},
                    "colourEvidence": {"trackIndex": 0, "mime": "video/hevc"},
                }],
                "sequences": [{
                    "id": "main", "width": 64, "height": 64,
                    "tracks": [{"id": "v", "kind": "video", "clips": [
                        {"id": "c", "mediaId": "m", "startUs": 0, "durationUs": 1_000_000}
                    ]}],
                }],
            },
            "mimes": mimes,
        }))
        .expect("query")
    }

    #[test]
    fn a_hardware_ten_bit_decoder_for_the_hdr_source_is_reported_as_supported() {
        let mimes = json!([{"mime": "video/hevc", "decoders": [
            {"hardware": false, "tenBit": true}, {"hardware": true, "tenBit": true},
        ]}]);
        assert_eq!(verdict(&query("PQ", mimes)), Verdict::HardwareTenBit);
    }

    #[test]
    fn an_hdr_source_without_a_hardware_ten_bit_decoder_or_probe_is_not_claimed_as_supported() {
        let software_only = json!([{"mime": "video/hevc", "decoders": [
            {"hardware": false, "tenBit": true}, {"hardware": true, "tenBit": false},
        ]}]);
        assert_eq!(
            verdict(&query("HLG", software_only)),
            Verdict::NoHardwareTenBit
        );
        assert_eq!(verdict(&query("PQ", json!([]))), Verdict::Unprobed);
    }
}
