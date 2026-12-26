use super::Span;
use super::markers;
use crate::edit::{ClipMove, Edge, TimelineEdit, TrimMode};
use crate::interaction::view;
use crate::model::{Clip, Project, Track, Us};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub enum RangeRefusal {
    LockedLink,
    MisalignedLink,
    KeyframedStart,
}

pub enum RangePlan {
    Ready(Vec<TimelineEdit>),
    Refused(RangeRefusal),
}

pub fn plan(project: &Project, range: Span) -> RangePlan {
    match refusal(view::tracks(project), range) {
        Some(reason) => RangePlan::Refused(reason),
        None => RangePlan::Ready(cut(project, range)),
    }
}

fn refusal(tracks: &[Track], range: Span) -> Option<RangeRefusal> {
    let affected: Vec<&Clip> = tracks
        .iter()
        .filter(|track| !track.locked)
        .flat_map(|track| &track.clips)
        .filter(|clip| clip.end_us() > range.start_us)
        .collect();
    let affected_links: HashSet<&str> = affected
        .iter()
        .filter_map(|clip| clip.link_id.as_deref())
        .collect();
    let linked: Vec<(bool, &Clip)> = tracks
        .iter()
        .flat_map(|track| track.clips.iter().map(move |clip| (track.locked, clip)))
        .filter(|(_, clip)| {
            clip.link_id
                .as_deref()
                .is_some_and(|link| affected_links.contains(link))
        })
        .collect();
    if linked.iter().any(|(locked, _)| *locked) {
        return Some(RangeRefusal::LockedLink);
    }
    if misaligned(&linked) {
        return Some(RangeRefusal::MisalignedLink);
    }
    let keyframed = affected
        .iter()
        .any(|clip| is_cut_at_start(clip, range) && has_keyframes(clip));
    keyframed.then_some(RangeRefusal::KeyframedStart)
}

fn misaligned(linked: &[(bool, &Clip)]) -> bool {
    let mut groups: HashMap<&str, HashSet<(Us, Us)>> = HashMap::new();
    for (_, clip) in linked {
        if let Some(link) = clip.link_id.as_deref() {
            groups
                .entry(link)
                .or_default()
                .insert((clip.start_us, clip.duration_us));
        }
    }
    groups.values().any(|pairs| pairs.len() > 1)
}

fn is_cut_at_start(clip: &Clip, range: Span) -> bool {
    clip.start_us >= range.start_us && clip.start_us < range.end_us && clip.end_us() > range.end_us
}

fn has_keyframes(clip: &Clip) -> bool {
    clip.keyframes.values().any(|frames| !frames.is_empty())
}

fn cut(project: &Project, range: Span) -> Vec<TimelineEdit> {
    let mut edits = Vec::new();
    let mut moves: Vec<ClipMove> = Vec::new();
    for track in view::tracks(project).iter().filter(|track| !track.locked) {
        let (track_edits, track_moves) = track_cut(track, range);
        edits.extend(track_edits);
        moves.extend(track_moves);
    }
    if !moves.is_empty() {
        edits.push(TimelineEdit::MoveClips { moves });
    }
    edits.extend(markers::marker_edits(view::markers(project), &[range], &[]));
    edits
}

fn track_cut(track: &Track, range: Span) -> (Vec<TimelineEdit>, Vec<ClipMove>) {
    let spanning = track
        .clips
        .iter()
        .find(|clip| clip.start_us < range.start_us && clip.end_us() > range.end_us);
    match spanning {
        Some(clip) => (split_and_ripple(clip, range), Vec::new()),
        None => sweep(track, range),
    }
}

fn split_and_ripple(clip: &Clip, range: Span) -> Vec<TimelineEdit> {
    vec![
        TimelineEdit::Split {
            clip_id: clip.id.clone(),
            at_us: range.end_us,
        },
        TimelineEdit::Trim {
            clip_id: clip.id.clone(),
            edge: Edge::End,
            delta_us: range.start_us - range.end_us,
            mode: TrimMode::Ripple,
        },
    ]
}

fn sweep(track: &Track, range: Span) -> (Vec<TimelineEdit>, Vec<ClipMove>) {
    let mut edits = Vec::new();
    let mut moves = Vec::new();
    for clip in &track.clips {
        if clip.end_us() <= range.start_us {
            continue;
        }
        if clip.start_us >= range.end_us {
            moves.push(move_to(track, clip, clip.start_us - range.duration_us()));
        } else if clip.start_us >= range.start_us && clip.end_us() <= range.end_us {
            edits.push(TimelineEdit::RemoveClip {
                clip_id: clip.id.clone(),
                ripple: false,
            });
        } else if clip.start_us < range.start_us {
            edits.push(normal_trim(clip, Edge::End, range.start_us - clip.end_us()));
        } else {
            edits.push(normal_trim(clip, Edge::Start, range.end_us - clip.start_us));
            moves.push(move_to(track, clip, range.start_us));
        }
    }
    (edits, moves)
}

fn move_to(track: &Track, clip: &Clip, start_us: Us) -> ClipMove {
    ClipMove {
        clip_id: clip.id.clone(),
        track_id: track.id.clone(),
        start_us,
    }
}

fn normal_trim(clip: &Clip, edge: Edge, delta_us: Us) -> TimelineEdit {
    TimelineEdit::Trim {
        clip_id: clip.id.clone(),
        edge,
        delta_us,
        mode: TrimMode::Normal,
    }
}
