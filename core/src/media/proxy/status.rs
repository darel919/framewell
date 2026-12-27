use super::verdict::{Cause, Verdict};
use crate::model::{Clip, Media, Project, Us};
use crate::reference::timeline::selection::{TrackList, media_of, track_list};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum ProxyStatus {
    Usable,
    NeedsRelink,
    NeedsRegenerate { cause: Cause },
}

impl ProxyStatus {
    pub fn warns(&self) -> bool {
        *self != Self::Usable
    }
}

pub fn of_media(offline: bool, verdict: Option<&Verdict>) -> Option<ProxyStatus> {
    if !offline {
        return None;
    }
    Some(match verdict {
        None => ProxyStatus::NeedsRelink,
        Some(Verdict::Regenerate { cause }) => ProxyStatus::NeedsRegenerate { cause: *cause },
        Some(Verdict::Reuse | Verdict::Migrate { .. }) => ProxyStatus::Usable,
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Query {
    pub project: Box<Project>,
    #[serde(default)]
    pub verdicts: BTreeMap<String, Verdict>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WarningSpan {
    pub media_id: String,
    pub start_us: Us,
    pub end_us: Us,
    pub status: ProxyStatus,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Warnings {
    pub media: BTreeMap<String, ProxyStatus>,
    pub spans: Vec<WarningSpan>,
}

pub fn warnings(query: &Query) -> Warnings {
    let project: &Project = &query.project;
    let media = project
        .media
        .iter()
        .filter_map(|item| {
            warning_of(item, &query.verdicts).map(|status| (item.id.clone(), status))
        })
        .collect();
    let spans = visible_clips(project)
        .into_iter()
        .filter_map(|clip| clip_warning(project, clip, &query.verdicts))
        .collect();
    Warnings { media, spans }
}

fn warning_of(media: &Media, verdicts: &BTreeMap<String, Verdict>) -> Option<ProxyStatus> {
    of_media(media.offline, verdicts.get(&media.id)).filter(ProxyStatus::warns)
}

fn clip_warning(
    project: &Project,
    clip: &Clip,
    verdicts: &BTreeMap<String, Verdict>,
) -> Option<WarningSpan> {
    let media = media_of(project, clip)?;
    let status = warning_of(media, verdicts)?;
    Some(WarningSpan {
        media_id: media.id.clone(),
        start_us: clip.start_us,
        end_us: clip.end_us(),
        status,
    })
}

fn visible_clips(project: &Project) -> Vec<&Clip> {
    let Some(sequence) = project.sequence(&project.active_sequence_id) else {
        return Vec::new();
    };
    track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .filter_map(|index| sequence.tracks.get(index))
        .flat_map(|track| track.clips.iter())
        .filter(|clip| clip.enabled)
        .collect()
}
