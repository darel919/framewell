use super::view::{self, all_clips, covers, editable_clips, track_of};
use crate::model::{Project, Track, Us};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashSet;

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Request {
    Expansion(ExpansionRequest),
    Lookup(LookupRequest),
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ExpansionRequest {
    ExpandLinked {
        project: Box<Project>,
        clip_ids: HashSet<String>,
        linked: bool,
    },
    ExpandEditable {
        project: Box<Project>,
        clip_ids: HashSet<String>,
        linked: bool,
    },
    UnlockedClips {
        project: Box<Project>,
        clip_ids: HashSet<String>,
    },
    SelectedTargets {
        project: Box<Project>,
        selected_ids: HashSet<String>,
        linked: bool,
    },
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum LookupRequest {
    ForwardOnTrack {
        project: Box<Project>,
        clip_id: String,
    },
    ClipsInRange {
        project: Box<Project>,
        start_us: Us,
        end_us: Us,
    },
    SelectsOnLongPress {
        selected_ids: HashSet<String>,
        clip_id: String,
    },
}

pub fn run(request: Request) -> Value {
    match request {
        Request::Expansion(request) => run_expansion(request),
        Request::Lookup(request) => run_lookup(request),
    }
}

fn run_expansion(request: ExpansionRequest) -> Value {
    match request {
        ExpansionRequest::ExpandLinked {
            project,
            clip_ids,
            linked,
        } => json!(sorted(expand_linked(
            view::tracks(&project),
            &clip_ids,
            linked
        ))),
        ExpansionRequest::ExpandEditable {
            project,
            clip_ids,
            linked,
        } => json!(expand_editable(view::tracks(&project), &clip_ids, linked)),
        ExpansionRequest::UnlockedClips { project, clip_ids } => {
            json!(unlocked_ids(view::tracks(&project), &clip_ids))
        }
        ExpansionRequest::SelectedTargets {
            project,
            selected_ids,
            linked,
        } => json!(selected_targets(
            view::tracks(&project),
            &selected_ids,
            linked
        )),
    }
}

fn run_lookup(request: LookupRequest) -> Value {
    match request {
        LookupRequest::ForwardOnTrack { project, clip_id } => {
            json!(sorted(forward_on_track(view::tracks(&project), &clip_id)))
        }
        LookupRequest::ClipsInRange {
            project,
            start_us,
            end_us,
        } => json!(clips_in_range(view::tracks(&project), start_us, end_us)),
        LookupRequest::SelectsOnLongPress {
            selected_ids,
            clip_id,
        } => json!(selects_on_long_press(&selected_ids, &clip_id)),
    }
}

fn sorted(ids: HashSet<String>) -> Vec<String> {
    let mut ids: Vec<String> = ids.into_iter().collect();
    ids.sort();
    ids
}

pub fn expand_linked(
    tracks: &[Track],
    clip_ids: &HashSet<String>,
    linked: bool,
) -> HashSet<String> {
    if !linked {
        return clip_ids.clone();
    }
    let links: HashSet<&str> = all_clips(tracks)
        .filter(|clip| clip_ids.contains(&clip.id))
        .filter_map(|clip| clip.link_id.as_deref())
        .collect();
    if links.is_empty() {
        return clip_ids.clone();
    }
    let peers = all_clips(tracks)
        .filter(|clip| {
            clip.link_id
                .as_deref()
                .is_some_and(|link| links.contains(link))
        })
        .map(|clip| clip.id.clone());
    clip_ids.iter().cloned().chain(peers).collect()
}

pub fn expand_editable(tracks: &[Track], clip_ids: &HashSet<String>, linked: bool) -> Vec<String> {
    let expanded = expand_linked(tracks, clip_ids, linked);
    unlocked_ids(tracks, &expanded)
}

pub fn unlocked_ids(tracks: &[Track], clip_ids: &HashSet<String>) -> Vec<String> {
    editable_clips(tracks)
        .filter(|clip| clip_ids.contains(&clip.id))
        .map(|clip| clip.id.clone())
        .collect()
}

pub fn unlocked_linked_ids(tracks: &[Track], link_ids: &HashSet<String>) -> Vec<String> {
    editable_clips(tracks)
        .filter(|clip| {
            clip.link_id
                .as_deref()
                .is_some_and(|link| link_ids.contains(link))
        })
        .map(|clip| clip.id.clone())
        .collect()
}

pub fn selected_targets(tracks: &[Track], selected: &HashSet<String>, linked: bool) -> Vec<String> {
    let unlocked: HashSet<String> = unlocked_ids(tracks, selected).into_iter().collect();
    expand_editable(tracks, &unlocked, linked)
}

pub fn playhead_targets(
    tracks: &[Track],
    selected: &HashSet<String>,
    linked: bool,
    at_us: Us,
) -> Vec<String> {
    let chosen = selected_targets(tracks, selected, linked);
    if !chosen.is_empty() {
        return chosen;
    }
    let under_playhead: HashSet<String> = tracks
        .iter()
        .filter(|track| !track.locked)
        .filter_map(|track| track.clips.iter().find(|clip| covers(clip, at_us)))
        .map(|clip| clip.id.clone())
        .collect();
    expand_editable(tracks, &under_playhead, linked)
}

pub fn forward_on_track(tracks: &[Track], clip_id: &str) -> HashSet<String> {
    let Some(track) = track_of(tracks, clip_id) else {
        return HashSet::new();
    };
    let Some(origin) = track.clips.iter().find(|clip| clip.id == clip_id) else {
        return HashSet::new();
    };
    track
        .clips
        .iter()
        .filter(|clip| clip.start_us >= origin.start_us)
        .map(|clip| clip.id.clone())
        .collect()
}

pub fn clips_in_range(tracks: &[Track], start_us: Us, end_us: Us) -> Vec<String> {
    let mut clips: Vec<_> = all_clips(tracks)
        .filter(|clip| clip.start_us < end_us && clip.end_us() > start_us)
        .collect();
    clips.sort_by_key(|clip| clip.start_us);
    clips.into_iter().map(|clip| clip.id.clone()).collect()
}

pub fn selects_on_long_press(selected: &HashSet<String>, clip_id: &str) -> bool {
    !selected.contains(clip_id)
}
