use super::clip;
use super::ripple;
use crate::edit::{Edge, TimelineEdit, TrimMode};
use crate::interaction::{selection, view};
use crate::model::{Project, Us};
use std::collections::HashSet;

pub fn split_at_playhead(
    project: &Project,
    selected: &HashSet<String>,
    linked: bool,
    at_us: Us,
) -> Vec<TimelineEdit> {
    let targets = selection::playhead_targets(view::tracks(project), selected, linked, at_us);
    clip::split_clips(project, &targets, at_us)
}

pub fn delete_selection(
    project: &Project,
    selected: &HashSet<String>,
    linked: bool,
    ripple_delete: bool,
) -> Vec<TimelineEdit> {
    let targets = selection::selected_targets(view::tracks(project), selected, linked);
    if targets.is_empty() {
        return Vec::new();
    }
    if ripple_delete {
        ripple::delete(project, &targets)
    } else {
        clip::remove_clips(&targets, false)
    }
}

pub fn trim_at_playhead(
    project: &Project,
    selected: &HashSet<String>,
    linked: bool,
    at_us: Us,
    edge: Edge,
) -> Vec<TimelineEdit> {
    let tracks = view::tracks(project);
    let targets = selection::playhead_targets(tracks, selected, linked, at_us);
    targets
        .iter()
        .filter_map(|clip_id| view::clip(tracks, clip_id))
        .filter(|clip| at_us > clip.start_us && at_us < clip.end_us())
        .map(|clip| {
            let delta_us = match edge {
                Edge::Start => at_us - clip.start_us,
                Edge::End => at_us - clip.end_us(),
            };
            TimelineEdit::Trim {
                clip_id: clip.id.clone(),
                edge,
                delta_us,
                mode: TrimMode::Normal,
            }
        })
        .collect()
}

pub fn link_selection(
    project: &Project,
    selected: &HashSet<String>,
    link_id: &str,
) -> Vec<TimelineEdit> {
    let targets = selection::unlocked_ids(view::tracks(project), selected);
    if targets.len() < 2 {
        return Vec::new();
    }
    clip::set_links(project, &targets, Some(link_id.to_string()))
}

pub fn unlink_selection(project: &Project, selected: &HashSet<String>) -> Vec<TimelineEdit> {
    let tracks = view::tracks(project);
    let unlocked = selection::unlocked_ids(tracks, selected);
    let link_ids: HashSet<String> = view::placed(tracks, &unlocked)
        .into_iter()
        .filter_map(|(_, clip)| clip.link_id.clone())
        .collect();
    let targets = selection::unlocked_linked_ids(tracks, &link_ids);
    clip::set_links(project, &targets, None)
}
