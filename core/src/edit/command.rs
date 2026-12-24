use crate::model::{Bin, Clip, ConformMode, Marker, Media, Track, TrackKind, Us};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Edge {
    Start,
    End,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TrimMode {
    Normal,
    Ripple,
    Roll,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipMove {
    pub clip_id: String,
    pub track_id: String,
    pub start_us: Us,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipPlacement {
    pub track_id: String,
    pub clip: Clip,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Command {
    SetSequenceRate {
        fps_num: u32,
        fps_den: u32,
    },
    SetProjectSettings {
        name: String,
        fps_num: u32,
        fps_den: u32,
        width: u32,
        height: u32,
    },
    AddMedia {
        media: Media,
    },
    UpdateMedia {
        media: Media,
    },
    RemoveMedia {
        media_id: String,
    },
    AddBin {
        bin: Bin,
    },
    UpdateBin {
        bin: Bin,
    },
    RemoveBin {
        bin_id: String,
    },
    MoveClips {
        moves: Vec<ClipMove>,
    },
    AddMarkers {
        markers: Vec<Marker>,
    },
    AddTrack {
        #[serde(default)]
        id: String,
        kind: TrackKind,
        name: String,
    },
    UpdateTrack {
        track: Track,
    },
    RemoveTrack {
        track_id: String,
    },
    AddClip {
        track_id: String,
        clip: Clip,
    },
    Batch {
        commands: Vec<Command>,
    },
    UpdateClip {
        clip: Clip,
    },
    RemoveClip {
        clip_id: String,
        ripple: bool,
    },
    MoveClip {
        clip_id: String,
        track_id: String,
        start_us: Us,
    },
    Split {
        clip_id: String,
        at_us: Us,
    },
    InsertClips {
        at_us: Us,
        placements: Vec<ClipPlacement>,
    },
    OverwriteClips {
        at_us: Us,
        placements: Vec<ClipPlacement>,
    },
    Slide {
        clip_id: String,
        delta_us: Us,
    },
    Trim {
        clip_id: String,
        edge: Edge,
        delta_us: Us,
        mode: TrimMode,
    },
    Slip {
        clip_id: String,
        delta_us: Us,
    },
    SetSpeed {
        clip_id: String,
        speed: f32,
    },
    SetClipConform {
        clip_id: String,
        mode: ConformMode,
    },
    AddMarker {
        marker: Marker,
    },
    UpdateMarker {
        marker: Marker,
    },
    RemoveMarker {
        marker_id: String,
    },
    AddSequence {
        name: String,
        fps_num: u32,
        fps_den: u32,
        width: u32,
        height: u32,
    },
    DuplicateSequence {
        name: String,
    },
    SwitchSequence {
        sequence_id: String,
    },
    RenameSequence {
        sequence_id: String,
        name: String,
    },
    RemoveSequence {
        sequence_id: String,
    },
}
