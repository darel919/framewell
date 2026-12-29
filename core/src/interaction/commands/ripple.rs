use super::Span;
use super::clip::remove_clips;
use super::markers;
use crate::edit::{ClipMove, Edge, TimelineEdit, TrimMode};
use crate::interaction::view;
use crate::model::{Clip, Project, Track, Us};
use std::collections::{HashMap, HashSet};

struct Edit {
    track_id: String,
    at_us: Us,
    shift_us: Us,
}

pub fn delete(project: &Project, clip_ids: &[String]) -> Vec<TimelineEdit> {
    let prefix = remove_clips(clip_ids, true);
    let edits = edits_of(project, clip_ids, |clip| -clip.duration_us);
    ripple_commands(project, prefix, &edits, clip_ids)
}

pub fn trim(project: &Project, clip_ids: &[String], edge: Edge, delta_us: Us) -> Vec<TimelineEdit> {
    let shift_us = if edge == Edge::End {
        delta_us
    } else {
        -delta_us
    };
    let trims: Vec<TimelineEdit> = clip_ids
        .iter()
        .map(|clip_id| TimelineEdit::Trim {
            clip_id: clip_id.clone(),
            edge,
            delta_us,
            mode: TrimMode::Ripple,
        })
        .collect();
    let edits = edits_of(project, clip_ids, |_| shift_us);
    ripple_commands(project, trims, &edits, clip_ids)
}

fn edits_of(project: &Project, clip_ids: &[String], shift: impl Fn(&Clip) -> Us) -> Vec<Edit> {
    let tracks = view::tracks(project);
    clip_ids
        .iter()
        .filter_map(|clip_id| {
            let clip = view::clip(tracks, clip_id)?;
            let track = view::track_of(tracks, clip_id)?;
            Some(Edit {
                track_id: track.id.clone(),
                at_us: clip.end_us(),
                shift_us: shift(clip),
            })
        })
        .collect()
}

fn ripple_commands(
    project: &Project,
    mut commands: Vec<TimelineEdit>,
    edits: &[Edit],
    edited: &[String],
) -> Vec<TimelineEdit> {
    let moves = follower_moves(project, edits, edited);
    if !moves.is_empty() {
        commands.push(TimelineEdit::MoveClips { moves });
    }
    commands.extend(marker_changes(project, edits));
    commands
}

fn marker_changes(project: &Project, edits: &[Edit]) -> Vec<TimelineEdit> {
    let removed: Vec<Span> = edits
        .iter()
        .filter(|edit| edit.shift_us < 0)
        .map(|edit| Span {
            start_us: edit.at_us + edit.shift_us,
            end_us: edit.at_us,
        })
        .collect();
    let mut inserted: Vec<(Us, Us)> = edits
        .iter()
        .filter(|edit| edit.shift_us > 0)
        .map(|edit| (edit.at_us, edit.shift_us))
        .collect();
    inserted.sort_unstable();
    inserted.dedup();
    markers::marker_edits(view::markers(project), &removed, &inserted)
}

fn follower_moves(project: &Project, edits: &[Edit], edited: &[String]) -> Vec<ClipMove> {
    let tracks = view::tracks(project);
    let edited_tracks: HashSet<&str> = edits.iter().map(|edit| edit.track_id.as_str()).collect();
    let shifts = link_shifts(tracks, edits, &edited_tracks);
    let mut moves = Vec::new();
    for track in tracks {
        for clip in &track.clips {
            if edited.contains(&clip.id) {
                continue;
            }
            let shift = clip
                .link_id
                .as_ref()
                .and_then(|link| shifts.get(link))
                .copied()
                .unwrap_or(0);
            let already = shift_at(edits, &track.id, clip.start_us);
            if shift != 0 && shift != already {
                moves.push(ClipMove {
                    clip_id: clip.id.clone(),
                    track_id: track.id.clone(),
                    start_us: clip.start_us + shift,
                });
            }
        }
    }
    moves
}

fn link_shifts(
    tracks: &[Track],
    edits: &[Edit],
    edited_tracks: &HashSet<&str>,
) -> HashMap<String, Us> {
    let mut shifts: HashMap<String, Us> = HashMap::new();
    for track in tracks
        .iter()
        .filter(|track| edited_tracks.contains(track.id.as_str()))
    {
        for clip in &track.clips {
            let Some(link) = clip.link_id.as_ref() else {
                continue;
            };
            let shift = shift_at(edits, &track.id, clip.start_us);
            let current = shifts.get(link).copied().unwrap_or(0);
            if shift.abs() > current.abs() {
                shifts.insert(link.clone(), shift);
            }
        }
    }
    shifts
}

fn shift_at(edits: &[Edit], track_id: &str, start_us: Us) -> Us {
    edits
        .iter()
        .filter(|edit| edit.track_id == track_id && edit.at_us <= start_us)
        .map(|edit| edit.shift_us)
        .sum()
}
