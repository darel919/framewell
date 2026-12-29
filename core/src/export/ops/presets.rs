use crate::export::geometry::Size;
use crate::export::presets::{self, custom};
use crate::model::Project;
use crate::render::hdr_display::{SequenceMaster, sequence_master};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    PresetCatalog {
        source_width: i64,
        source_height: i64,
    },
    PresetDefault {
        project: Box<Project>,
        ids: Vec<String>,
    },
    PresetResolve {
        id: String,
    },
    CustomCheck {
        text: String,
        source_width: i64,
        source_height: i64,
        encoder_accepts: Option<bool>,
    },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::PresetCatalog {
            source_width,
            source_height,
        } => json!(presets::catalog(size(source_width, source_height))),
        Request::PresetDefault { project, ids } => json!(default_preset(&project, &ids)),
        Request::PresetResolve { id } => json!(presets::resolve(&id)),
        Request::CustomCheck {
            text,
            source_width,
            source_height,
            encoder_accepts,
        } => json!(custom::check(
            &text,
            size(source_width, source_height),
            encoder_accepts
        )),
    })
}

fn size(width: i64, height: i64) -> Size {
    Size { width, height }
}

fn default_preset(project: &Project, ids: &[String]) -> Option<String> {
    let hdr = matches!(
        sequence_master(project),
        SequenceMaster::Pq | SequenceMaster::Hlg
    );
    let candidates: Vec<_> = presets::all()
        .into_iter()
        .filter(|preset| ids.contains(&preset.id) && preset.hdr == hdr)
        .collect();
    candidates
        .iter()
        .find(|preset| {
            preset.delivery.is_none()
                && preset.short_edge == 1080
                && preset.frame_rate.num == 30
                && preset.frame_rate.den == 1
                && preset.video_mime == if hdr { "video/hevc" } else { "video/avc" }
        })
        .or_else(|| candidates.first())
        .map(|preset| preset.id.clone())
}

#[cfg(test)]
mod tests {
    use super::default_preset;
    use crate::model::{ColourIntent, Project};

    #[test]
    fn default_matches_sequence_master_and_never_falls_back_to_sdr_for_hdr() {
        let mut project = Project::default();
        let ids = vec!["h264-1080p-30".to_owned(), "hevc-1080p-30-hdr10".to_owned()];
        project.sequences[0].colour_policy.intent = ColourIntent::Pq;
        assert_eq!(
            default_preset(&project, &ids).as_deref(),
            Some(ids[1].as_str())
        );
        assert_eq!(default_preset(&project, &ids[..1]), None);
        project.sequences[0].colour_policy.intent = ColourIntent::Rec709;
        assert_eq!(
            default_preset(&project, &ids).as_deref(),
            Some(ids[0].as_str())
        );
    }
}
