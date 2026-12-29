use super::range::TimeRange;
use crate::edit::{ClipMove, Edge, TimelineEdit, TrimMode};
use crate::model::{Clip, Marker, Us};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CutTarget {
    pub clip: Clip,
    pub track_locked: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CutFollower {
    pub clip: Clip,
    pub track_id: String,
    pub track_locked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CutRefusal {
    Locked,
    Misaligned,
    Keyframed,
    NothingToKeep,
}

#[derive(Debug, Serialize)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum CutPlan {
    Ready { commands: Vec<TimelineEdit> },
    Refused { reason: CutRefusal },
}

pub fn plan_silence_cuts(
    targets: &[CutTarget],
    ranges: &[TimeRange],
    followers: &[CutFollower],
    markers: &[Marker],
) -> CutPlan {
    let Some(primary) = targets.first().map(|target| &target.clip) else {
        return CutPlan::Ready {
            commands: Vec::new(),
        };
    };
    if ranges.is_empty() {
        return CutPlan::Ready {
            commands: Vec::new(),
        };
    }
    if let Some(reason) = refusal_for(targets, primary, ranges) {
        return CutPlan::Refused { reason };
    }
    if followers.iter().any(|follower| follower.track_locked) {
        return CutPlan::Refused {
            reason: CutRefusal::Locked,
        };
    }
    let mut commands: Vec<TimelineEdit> = targets
        .iter()
        .flat_map(|target| cut_commands(&target.clip, ranges))
        .collect();
    commands.extend(follower_moves(followers, ranges));
    commands.extend(marker_moves(markers, ranges));
    CutPlan::Ready { commands }
}

fn refusal_for(targets: &[CutTarget], primary: &Clip, ranges: &[TimeRange]) -> Option<CutRefusal> {
    if targets.iter().any(|target| target.track_locked) {
        Some(CutRefusal::Locked)
    } else if targets
        .iter()
        .any(|target| is_misaligned(&target.clip, primary))
    {
        Some(CutRefusal::Misaligned)
    } else if targets.iter().any(|target| has_keyframes(&target.clip)) {
        Some(CutRefusal::Keyframed)
    } else if removed_us(ranges) >= primary.duration_us {
        Some(CutRefusal::NothingToKeep)
    } else {
        None
    }
}

fn is_misaligned(clip: &Clip, primary: &Clip) -> bool {
    clip.start_us != primary.start_us || clip.duration_us != primary.duration_us
}

fn has_keyframes(clip: &Clip) -> bool {
    clip.keyframes.values().any(|keys| !keys.is_empty())
}

fn cut_commands(clip: &Clip, ranges: &[TimeRange]) -> Vec<TimelineEdit> {
    let mut current_end = clip.end_us();
    let mut commands = Vec::new();
    for range in ranges.iter().rev() {
        commands.extend(remove_range(clip, range, current_end));
        current_end = range.start_us;
    }
    commands
}

fn remove_range(clip: &Clip, range: &TimeRange, current_end: Us) -> Vec<TimelineEdit> {
    if range.start_us == clip.start_us {
        return vec![ripple_trim(clip, Edge::Start, range.duration_us())];
    }
    let mut edits = Vec::new();
    if range.end_us < current_end {
        edits.push(TimelineEdit::Split {
            clip_id: clip.id.clone(),
            at_us: range.end_us,
        });
    }
    edits.push(ripple_trim(clip, Edge::End, range.start_us - range.end_us));
    edits
}

fn ripple_trim(clip: &Clip, edge: Edge, delta_us: Us) -> TimelineEdit {
    TimelineEdit::Trim {
        clip_id: clip.id.clone(),
        edge,
        delta_us,
        mode: TrimMode::Ripple,
    }
}

fn follower_moves(followers: &[CutFollower], ranges: &[TimeRange]) -> Option<TimelineEdit> {
    if followers.is_empty() {
        return None;
    }
    let removed = removed_us(ranges);
    let moves = followers
        .iter()
        .map(|follower| ClipMove {
            clip_id: follower.clip.id.clone(),
            track_id: follower.track_id.clone(),
            start_us: follower.clip.start_us - removed,
        })
        .collect();
    Some(TimelineEdit::MoveClips { moves })
}

fn marker_moves(markers: &[Marker], ranges: &[TimeRange]) -> Vec<TimelineEdit> {
    markers
        .iter()
        .filter_map(|marker| {
            let removed = removed_before(marker.time_us, ranges);
            (removed != 0).then(|| TimelineEdit::UpdateMarker {
                marker: Marker {
                    time_us: marker.time_us - removed,
                    ..marker.clone()
                },
            })
        })
        .collect()
}

fn removed_before(time_us: Us, ranges: &[TimeRange]) -> Us {
    ranges
        .iter()
        .map(|range| (time_us.min(range.end_us) - range.start_us).max(0))
        .sum()
}

fn removed_us(ranges: &[TimeRange]) -> Us {
    ranges.iter().map(TimeRange::duration_us).sum()
}
