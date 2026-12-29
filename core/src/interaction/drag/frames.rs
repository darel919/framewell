use super::session::Kind;
use super::{Frame, MIN_CLIP_US};
use crate::edit::Edge;
use crate::model::{Clip, Us};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Group,
    LeftNeighbour,
    RightNeighbour,
}

pub struct Member {
    pub clip: Clip,
    pub track_id: String,
    pub role: Role,
}

pub fn frames(
    kind: Kind,
    members: &[Member],
    primary: &str,
    delta_us: Us,
    target: &str,
) -> Vec<Frame> {
    members
        .iter()
        .map(|member| frame(kind, member, primary, delta_us, target))
        .collect()
}

pub fn clamp_trim(clip: &Clip, edge: Edge, delta_us: Us) -> Us {
    match edge {
        Edge::Start => delta_us
            .max(-clip.start_us)
            .min(clip.duration_us - MIN_CLIP_US),
        Edge::End => delta_us.max(MIN_CLIP_US - clip.duration_us),
    }
}

fn frame(kind: Kind, member: &Member, primary: &str, delta_us: Us, target: &str) -> Frame {
    let clip = &member.clip;
    let base = Frame::of(clip, &member.track_id);
    match member.role {
        Role::LeftNeighbour if clip.reversed => reverse_trim(base, clip, Edge::End, delta_us),
        Role::LeftNeighbour => Frame {
            duration_us: clip.duration_us + delta_us,
            ..base
        },
        Role::RightNeighbour => shifted(base, clip, delta_us),
        Role::Group => group_frame(kind, member, primary, delta_us, target, base),
    }
}

fn group_frame(
    kind: Kind,
    member: &Member,
    primary: &str,
    delta_us: Us,
    target: &str,
    base: Frame,
) -> Frame {
    let clip = &member.clip;
    match kind {
        Kind::Move => Frame {
            track_id: moved_track(member, primary, target),
            start_us: (clip.start_us + delta_us).max(0),
            ..base
        },
        Kind::Trim(edge) => trimmed(base, clip, edge, delta_us),
        Kind::Slip => Frame {
            source_in_us: slipped(clip, delta_us),
            ..base
        },
        Kind::Slide => Frame {
            start_us: clip.start_us + delta_us,
            ..base
        },
    }
}

fn moved_track(member: &Member, primary: &str, target: &str) -> String {
    if member.clip.id == primary {
        target.to_string()
    } else {
        member.track_id.clone()
    }
}

fn trimmed(base: Frame, clip: &Clip, edge: Edge, delta_us: Us) -> Frame {
    let applied = clamp_trim(clip, edge, delta_us);
    if clip.reversed {
        return reverse_trim(base, clip, edge, applied);
    }
    match edge {
        Edge::Start => Frame {
            start_us: clip.start_us + applied,
            duration_us: clip.duration_us - applied,
            source_in_us: slipped(clip, applied),
            ..base
        },
        Edge::End => Frame {
            duration_us: clip.duration_us + applied,
            ..base
        },
    }
}

fn shifted(base: Frame, clip: &Clip, delta_us: Us) -> Frame {
    if clip.reversed {
        return reverse_trim(base, clip, Edge::Start, delta_us);
    }
    Frame {
        start_us: clip.start_us + delta_us,
        duration_us: clip.duration_us - delta_us,
        source_in_us: slipped(clip, delta_us),
        ..base
    }
}

fn slipped(clip: &Clip, delta_us: Us) -> Us {
    crate::retime::slipped_source(clip, delta_us).max(0)
}

fn reverse_trim(base: Frame, clip: &Clip, edge: Edge, delta: Us) -> Frame {
    let mut trimmed = clip.clone();
    match edge {
        Edge::Start => crate::edit::trim::move_start(&mut trimmed, delta, false),
        Edge::End => crate::edit::trim::move_end(&mut trimmed, delta),
    }
    Frame {
        start_us: trimmed.start_us,
        duration_us: trimmed.duration_us,
        source_in_us: trimmed.source_in_us,
        ..base
    }
}
