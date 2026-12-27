use crate::model::{Clip, HeldValue, Project, TrackKind, Us, picture_held_fields};
use serde::Serialize;

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeldSpan {
    pub start_us: Us,
    pub end_us: Us,
    pub fields: Vec<String>,
}

pub fn held_spans(project: &Project) -> Vec<HeldSpan> {
    if project.held.is_empty() {
        return Vec::new();
    }
    let Some(sequence) = project.sequence(&project.active_sequence_id) else {
        return Vec::new();
    };
    sequence
        .tracks
        .iter()
        .filter(|track| track.kind == TrackKind::Video && !track.mute)
        .flat_map(|track| &track.clips)
        .filter(|clip| clip.enabled)
        .filter_map(|clip| held_span(&project.held, clip))
        .collect()
}

pub fn held_at(project: &Project, time_us: Us) -> bool {
    held_spans(project)
        .iter()
        .any(|span| (span.start_us..span.end_us).contains(&time_us))
}

fn held_span(held: &[HeldValue], clip: &Clip) -> Option<HeldSpan> {
    let fields: Vec<String> = picture_held_fields(held, clip)
        .into_iter()
        .map(str::to_owned)
        .collect();
    (!fields.is_empty()).then(|| HeldSpan {
        start_us: clip.start_us,
        end_us: clip.end_us(),
        fields,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn project(held: serde_json::Value) -> Project {
        let mut value = json!({
            "id": "p",
            "activeSequenceId": "sequence-main",
            "sequences": [{
                "id": "sequence-main",
                "tracks": [{
                    "id": "track-1",
                    "kind": "video",
                    "clips": [{
                        "id": "clip-1",
                        "enabled": true,
                        "startUs": 1000,
                        "durationUs": 2000
                    }]
                }]
            }]
        });
        value["held"] = held;
        serde_json::from_value(value).expect("project decodes")
    }

    #[test]
    fn a_held_source_profile_marks_the_clip_span_unavailable() {
        let project = project(json!([
            { "owner": "clip-1", "field": "sourceProfile", "raw": "\"appleLog3\"" }
        ]));

        assert_eq!(
            held_spans(&project),
            vec![HeldSpan {
                start_us: 1000,
                end_us: 3000,
                fields: vec!["sourceProfile".to_owned()],
            }]
        );
        assert!(held_at(&project, 1000));
        assert!(!held_at(&project, 3000));
    }

    #[test]
    fn a_held_lut_field_without_a_lut_changes_nothing_on_screen() {
        let project = project(json!([
            { "owner": "clip-1", "field": "lutKind", "raw": "\"mystery\"" }
        ]));

        assert!(held_spans(&project).is_empty());
        assert!(!held_at(&project, 1500));
    }
}
