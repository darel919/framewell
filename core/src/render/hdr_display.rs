use crate::color::hdr::Hdr;
use crate::model::Project;
use crate::reference::timeline::selection::{TrackList, media_of, track_list};
use crate::reference::timeline::source::source_hdr;
use crate::render::output::active_sequence;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HdrRequest {
    pub project: Box<Project>,
    #[serde(default)]
    pub clip: Option<crate::model::Clip>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RangeRequest {
    pub project: Box<Project>,
    #[serde(default)]
    pub software: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PreviewRange {
    Sdr,
    Hdr,
    ToneMappedMixed,
    ToneMappedSoftware,
}

pub fn timeline_is_hdr(project: &Project) -> bool {
    timeline_hdr(project).is_some()
}

pub fn timeline_hdr(project: &Project) -> Option<Hdr> {
    uniform(&visible_transfers(project))
}

pub fn preview_range(project: &Project, software: bool) -> PreviewRange {
    let transfers = visible_transfers(project);
    if transfers.iter().all(Option::is_none) {
        PreviewRange::Sdr
    } else if software {
        PreviewRange::ToneMappedSoftware
    } else if uniform(&transfers).is_some() {
        PreviewRange::Hdr
    } else {
        PreviewRange::ToneMappedMixed
    }
}

fn visible_transfers(project: &Project) -> Vec<Option<Hdr>> {
    let Ok(sequence) = active_sequence(project) else {
        return Vec::new();
    };
    track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .flat_map(|index| &sequence.tracks[index].clips)
        .filter_map(|clip| media_of(project, clip))
        .map(source_hdr)
        .collect()
}

fn uniform(transfers: &[Option<Hdr>]) -> Option<Hdr> {
    let first = (*transfers.first()?)?;
    transfers
        .iter()
        .all(|transfer| *transfer == Some(first))
        .then_some(first)
}
