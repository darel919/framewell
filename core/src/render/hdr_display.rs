use crate::color::hdr::Hdr;
use crate::model::Project;
use crate::reference::timeline::selection::{TrackList, media_of, track_list};
use crate::render::output::active_sequence;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HdrRequest {
    pub project: Box<Project>,
}

pub fn timeline_is_hdr(project: &Project) -> bool {
    timeline_hdr(project).is_some()
}

pub fn timeline_hdr(project: &Project) -> Option<Hdr> {
    let sequence = active_sequence(project).ok()?;
    track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .flat_map(|index| &sequence.tracks[index].clips)
        .filter_map(|clip| media_of(project, clip))
        .find_map(|media| Hdr::of(media.colour))
}
