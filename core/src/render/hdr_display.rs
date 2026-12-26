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
    let Ok(sequence) = active_sequence(project) else {
        return false;
    };
    track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .flat_map(|index| &sequence.tracks[index].clips)
        .filter_map(|clip| media_of(project, clip))
        .any(|media| Hdr::of(media.colour).is_some())
}
