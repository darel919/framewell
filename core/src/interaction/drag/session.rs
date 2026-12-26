use super::frames::{self, Member, Role};
use super::slide::SlideSpan;
use super::{Begin, Grab, Preview, Tool};
use crate::edit::{Edge, TimelineEdit};
use crate::interaction::commands;
use crate::interaction::selection;
use crate::interaction::snap::{Snapped, snap_delta, snap_points};
use crate::interaction::view;
use crate::model::{Clip, Project, Track, TrackKind, Us};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Move,
    Slip,
    Slide,
    Trim(Edge),
}

impl Kind {
    fn of(grab: Grab, tool: Tool) -> Self {
        if let Some(edge) = grab.trim_edge() {
            return Self::Trim(edge);
        }
        match tool {
            Tool::Slip => Self::Slip,
            Tool::Slide => Self::Slide,
            Tool::Select | Tool::Ripple | Tool::Roll => Self::Move,
        }
    }
}

pub struct Session {
    kind: Kind,
    tool: Tool,
    primary: Clip,
    origin: TrackSlot,
    tracks: Vec<TrackSlot>,
    group: Vec<String>,
    members: Vec<Member>,
    span: Option<SlideSpan>,
    snap: Option<Snap>,
    delta_us: Us,
    lock_us: Option<Us>,
    lock_event: bool,
    target: String,
}

struct Snap {
    points: Vec<Us>,
    threshold_us: Us,
}

struct TrackSlot {
    id: String,
    kind: TrackKind,
    locked: bool,
}

impl TrackSlot {
    fn of(track: &Track) -> Self {
        Self {
            id: track.id.clone(),
            kind: track.kind,
            locked: track.locked,
        }
    }
}

impl Session {
    pub fn start(begin: Begin) -> Option<Self> {
        let Begin {
            project,
            clip_id,
            grab,
            tool,
            selected_ids,
            linked,
            playhead_us,
            snapping,
            threshold_us,
        } = begin;
        let tracks = view::tracks(&project);
        let primary = view::clip(tracks, &clip_id)?.clone();
        let origin = TrackSlot::of(view::track_of(tracks, &clip_id)?);
        let kind = Kind::of(grab, tool);
        let selected: HashSet<String> = selected_ids.into_iter().collect();
        let (group, span) = group_of(kind, &project, &clip_id, &selected, linked);
        let excluded: HashSet<String> = group.iter().cloned().collect();
        let snap = snapping.then(|| Snap {
            points: snap_points(tracks, view::markers(&project), &excluded, playhead_us),
            threshold_us,
        });
        let members = members_of(tracks, &group, span.as_ref());
        let mut session = Self {
            kind,
            tool,
            primary,
            origin,
            tracks: tracks.iter().map(TrackSlot::of).collect(),
            group,
            members,
            span,
            snap,
            delta_us: 0,
            lock_us: None,
            lock_event: false,
            target: String::new(),
        };
        session.update(0, None);
        session.lock_event = false;
        Some(session)
    }

    pub fn update(&mut self, raw_us: Us, hovered: Option<&str>) {
        let (snapped, target) = self.outcome(raw_us, hovered);
        self.delta_us = snapped.delta_us;
        self.lock_event = snapped.lock_us.is_some() && snapped.lock_us != self.lock_us;
        self.lock_us = snapped.lock_us;
        self.target = target;
    }

    pub fn preview(&self) -> Preview {
        Preview {
            group: self.group.clone(),
            frames: frames::frames(
                self.kind,
                &self.members,
                &self.primary.id,
                self.delta_us,
                &self.target,
            ),
            snap_locked: self.lock_event,
        }
    }

    pub fn commands(&self, project: &Project) -> Vec<TimelineEdit> {
        match self.kind {
            Kind::Move => self.move_edits(project),
            _ if self.delta_us == 0 => Vec::new(),
            Kind::Trim(edge) => commands::trim_clips(
                project,
                &self.group,
                edge,
                self.delta_us,
                self.tool.trim_mode(),
            ),
            Kind::Slip => commands::slip_clips(&self.group, self.delta_us),
            Kind::Slide => vec![TimelineEdit::Slide {
                clip_id: self.primary.id.clone(),
                delta_us: self.delta_us,
            }],
        }
    }

    fn move_edits(&self, project: &Project) -> Vec<TimelineEdit> {
        let current =
            view::track_of(view::tracks(project), &self.primary.id).map(|track| track.id.as_str());
        if self.delta_us == 0 && current == Some(self.target.as_str()) {
            return Vec::new();
        }
        commands::move_clips(
            project,
            &self.group,
            &self.primary.id,
            self.delta_us,
            &self.target,
        )
    }

    fn outcome(&self, raw_us: Us, hovered: Option<&str>) -> (Snapped, String) {
        let snapped = match self.kind {
            Kind::Move | Kind::Slide => self.body_delta(raw_us),
            Kind::Slip => Snapped::unlocked(raw_us),
            Kind::Trim(edge) => self.trim_delta(edge, raw_us),
        };
        (snapped, self.target_for(hovered))
    }

    fn body_delta(&self, raw_us: Us) -> Snapped {
        let clip = &self.primary;
        let snapped = self.snapped(&[clip.start_us + raw_us, clip.end_us() + raw_us], raw_us);
        let limited = match (self.kind, &self.span) {
            (Kind::Slide, Some(span)) => span.clamp(snapped.delta_us),
            (Kind::Move, _) => snapped.delta_us.max(-self.earliest_start()),
            _ => snapped.delta_us,
        };
        snapped.limited_to(limited)
    }

    fn trim_delta(&self, edge: Edge, raw_us: Us) -> Snapped {
        let edge_us = match edge {
            Edge::Start => self.primary.start_us,
            Edge::End => self.primary.end_us(),
        };
        let snapped = self.snapped(&[edge_us + raw_us], raw_us);
        let limited = frames::clamp_trim(&self.primary, edge, snapped.delta_us);
        snapped.limited_to(limited)
    }

    fn snapped(&self, edges: &[Us], raw_us: Us) -> Snapped {
        self.snap.as_ref().map_or_else(
            || Snapped::unlocked(raw_us),
            |snap| snap_delta(edges, &snap.points, raw_us, snap.threshold_us),
        )
    }

    fn earliest_start(&self) -> Us {
        self.members
            .iter()
            .map(|member| member.clip.start_us)
            .min()
            .unwrap_or(self.primary.start_us)
    }

    fn target_for(&self, hovered: Option<&str>) -> String {
        hovered
            .and_then(|id| self.tracks.iter().find(|track| track.id == id))
            .filter(|track| track.kind == self.origin.kind && !track.locked)
            .map_or_else(|| self.origin.id.clone(), |track| track.id.clone())
    }
}

fn group_of(
    kind: Kind,
    project: &Project,
    clip_id: &str,
    selected: &HashSet<String>,
    linked: bool,
) -> (Vec<String>, Option<SlideSpan>) {
    let tracks = view::tracks(project);
    match kind {
        Kind::Slide => {
            let span = SlideSpan::of(tracks, &project.media, clip_id);
            (span.group.clone(), Some(span))
        }
        Kind::Move | Kind::Slip => {
            let base = if selected.contains(clip_id) {
                selected.clone()
            } else {
                HashSet::from([clip_id.to_string()])
            };
            (selection::expand_editable(tracks, &base, linked), None)
        }
        Kind::Trim(_) => {
            let base = HashSet::from([clip_id.to_string()]);
            (selection::expand_editable(tracks, &base, linked), None)
        }
    }
}

fn members_of(tracks: &[Track], group: &[String], span: Option<&SlideSpan>) -> Vec<Member> {
    let mut members: Vec<Member> = view::placed(tracks, group)
        .into_iter()
        .map(|(track, clip)| member(track, clip, Role::Group))
        .collect();
    if let Some(span) = span {
        members.extend(neighbours(tracks, &span.left, group, Role::LeftNeighbour));
        members.extend(neighbours(tracks, &span.right, group, Role::RightNeighbour));
    }
    members
}

fn neighbours(tracks: &[Track], ids: &[String], group: &[String], role: Role) -> Vec<Member> {
    view::placed(tracks, ids)
        .into_iter()
        .filter(|(_, clip)| !group.contains(&clip.id))
        .map(|(track, clip)| member(track, clip, role))
        .collect()
}

fn member(track: &Track, clip: &Clip, role: Role) -> Member {
    Member {
        clip: clip.clone(),
        track_id: track.id.clone(),
        role,
    }
}
