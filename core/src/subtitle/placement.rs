use super::Cue;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

const PRIMARY_TRACK: &str = "CC1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    Merge,
    Replace,
    NewTrack,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanRequest {
    pub cues: Vec<Cue>,
    pub offset_us: i64,
    pub mode: Mode,
    pub tracks: Vec<TrackView>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackView {
    pub id: String,
    pub name: String,
    pub locked: bool,
    pub clips: Vec<ClipView>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipView {
    pub id: String,
    pub caption: bool,
    pub start_us: i64,
    pub end_us: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    pub track_id: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Placement {
    pub target: usize,
    pub start_us: i64,
    pub end_us: i64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub existing_captions: usize,
    pub targets: Vec<Target>,
    pub remove_clip_ids: Vec<String>,
    pub placements: Vec<Placement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportError {
    InvalidTiming,
    OutOfRange,
    PrimaryLocked,
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTiming => {
                f.write_str("caption timing must be non-negative and end after it starts")
            }
            Self::OutOfRange => f.write_str("caption timing is out of range"),
            Self::PrimaryLocked => write!(f, "caption track {PRIMARY_TRACK} is locked"),
        }
    }
}

impl std::error::Error for ImportError {}

pub fn plan(request: PlanRequest) -> Result<Plan, ImportError> {
    if request.offset_us < 0 {
        return Err(ImportError::InvalidTiming);
    }
    let existing_captions = primary_captions(&request.tracks);
    let (mut board, removed) = Board::open(&request.tracks, request.mode)?;
    let mut cues = request.cues;
    cues.sort_by_key(|cue| cue.start_us);
    for cue in cues {
        let (start, end) = absolute_span(&cue, request.offset_us)?;
        board.place(start, end, cue.text);
    }
    Ok(board.into_plan(existing_captions, removed))
}

fn primary_captions(tracks: &[TrackView]) -> usize {
    tracks
        .iter()
        .find(|track| track.name == PRIMARY_TRACK)
        .map_or(0, |track| {
            track.clips.iter().filter(|clip| clip.caption).count()
        })
}

fn absolute_span(cue: &Cue, offset_us: i64) -> Result<(i64, i64), ImportError> {
    let start = offset_us
        .checked_add(cue.start_us)
        .ok_or(ImportError::OutOfRange)?;
    let end = offset_us
        .checked_add(cue.end_us)
        .ok_or(ImportError::OutOfRange)?;
    if start < 0 || end <= start {
        return Err(ImportError::InvalidTiming);
    }
    Ok((start, end))
}

fn caption_number(name: &str) -> Option<u32> {
    let number: u32 = name.strip_prefix("CC")?.parse().ok()?;
    (number > 0 && name == format!("CC{number}")).then_some(number)
}

struct Lane {
    track_id: Option<String>,
    name: String,
    spans: BTreeMap<i64, i64>,
    target: Option<usize>,
}

impl Lane {
    fn new(track_id: Option<String>, name: String) -> Self {
        Self {
            track_id,
            name,
            spans: BTreeMap::new(),
            target: None,
        }
    }

    fn of_track(track: &TrackView, keep: impl Fn(&ClipView) -> bool) -> Self {
        let spans = track
            .clips
            .iter()
            .filter(|clip| keep(clip))
            .map(|clip| (clip.start_us, clip.end_us))
            .collect();
        Self {
            track_id: Some(track.id.clone()),
            name: track.name.clone(),
            spans,
            target: None,
        }
    }

    fn is_free(&self, start: i64, end: i64) -> bool {
        self.spans
            .range(..end)
            .next_back()
            .is_none_or(|(_, &previous_end)| previous_end <= start)
    }
}

struct Board {
    lanes: Vec<Lane>,
    names: BTreeSet<String>,
    targets: Vec<Target>,
    placements: Vec<Placement>,
}

impl Board {
    fn open(tracks: &[TrackView], mode: Mode) -> Result<(Self, Vec<String>), ImportError> {
        let mut board = Self {
            lanes: Vec::new(),
            names: tracks.iter().map(|track| track.name.clone()).collect(),
            targets: Vec::new(),
            placements: Vec::new(),
        };
        if mode == Mode::NewTrack {
            return Ok((board, Vec::new()));
        }
        let removed = board.open_primary(tracks, mode == Mode::Replace)?;
        board.open_additional(tracks);
        Ok((board, removed))
    }

    fn open_primary(
        &mut self,
        tracks: &[TrackView],
        replace: bool,
    ) -> Result<Vec<String>, ImportError> {
        let Some(track) = tracks.iter().find(|track| track.name == PRIMARY_TRACK) else {
            self.add_lane(Lane::new(None, PRIMARY_TRACK.to_owned()));
            return Ok(Vec::new());
        };
        if track.locked {
            return Err(ImportError::PrimaryLocked);
        }
        let dropped = |clip: &ClipView| replace && clip.caption;
        let removed = track
            .clips
            .iter()
            .filter(|clip| dropped(clip))
            .map(|clip| clip.id.clone())
            .collect();
        self.add_lane(Lane::of_track(track, |clip| !dropped(clip)));
        Ok(removed)
    }

    fn open_additional(&mut self, tracks: &[TrackView]) {
        let mut additional: Vec<(u32, &TrackView)> = tracks
            .iter()
            .filter(|track| !track.locked)
            .filter_map(|track| {
                caption_number(&track.name)
                    .filter(|number| *number > 1)
                    .map(|number| (number, track))
            })
            .collect();
        additional.sort_by_key(|(number, _)| *number);
        for (_, track) in additional {
            self.add_lane(Lane::of_track(track, |_| true));
        }
    }

    fn place(&mut self, start: i64, end: i64, text: String) {
        let lane = self.lane_for(start, end);
        let target = self.target_of(lane);
        self.lanes[lane].spans.insert(start, end);
        self.placements.push(Placement {
            target,
            start_us: start,
            end_us: end,
            text,
        });
    }

    fn lane_for(&mut self, start: i64, end: i64) -> usize {
        match self.lanes.iter().position(|lane| lane.is_free(start, end)) {
            Some(index) => index,
            None => {
                let name = self.next_caption_name();
                self.add_lane(Lane::new(None, name));
                self.lanes.len() - 1
            }
        }
    }

    fn target_of(&mut self, index: usize) -> usize {
        let lane = &mut self.lanes[index];
        if let Some(target) = lane.target {
            return target;
        }
        self.targets.push(Target {
            track_id: lane.track_id.clone(),
            name: lane.name.clone(),
        });
        let target = self.targets.len() - 1;
        lane.target = Some(target);
        target
    }

    fn next_caption_name(&self) -> String {
        let mut number = 1;
        while self.names.contains(&format!("CC{number}")) {
            number += 1;
        }
        format!("CC{number}")
    }

    fn add_lane(&mut self, lane: Lane) {
        self.names.insert(lane.name.clone());
        self.lanes.push(lane);
    }

    fn into_plan(self, existing_captions: usize, remove_clip_ids: Vec<String>) -> Plan {
        Plan {
            existing_captions,
            targets: self.targets,
            remove_clip_ids,
            placements: self.placements,
        }
    }
}
