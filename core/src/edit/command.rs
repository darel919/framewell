use super::history::Scope;
use crate::model::{
    BackgroundMatte, Bin, Clip, ColourIntent, ConformMode, EasePreset, InputOverride,
    LutColourSpace, LutKind, Marker, Media, NewVisualClipSize, PreMapping, Renderer, SourceProfile,
    Track, TrackKind, Us,
};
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
#[serde(
    tag = "scope",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Command {
    Project(ProjectEdit),
    Timeline {
        sequence_id: String,
        #[serde(flatten)]
        edit: Box<TimelineEdit>,
    },
}

impl Command {
    pub fn timeline(sequence_id: impl Into<String>, edit: TimelineEdit) -> Self {
        Self::Timeline {
            sequence_id: sequence_id.into(),
            edit: Box::new(edit),
        }
    }

    pub fn undo_scope(&self) -> Option<Scope> {
        match self {
            Self::Project(ProjectEdit::SwitchSequence { .. }) => None,
            Self::Project(_) => Some(Scope::Project),
            Self::Timeline { sequence_id, .. } => Some(Scope::Sequence(sequence_id.clone())),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ProjectEdit {
    SetProjectName {
        name: String,
    },
    SetRenderer {
        renderer: Renderer,
    },
    SetNewVisualClipSize {
        #[serde(default)]
        size: Option<NewVisualClipSize>,
    },
    AddMedia {
        media: Box<Media>,
    },
    UpdateMedia {
        media: Box<Media>,
    },
    SetAssetInput {
        media_id: String,
        assumption: bool,
        #[serde(default)]
        input: Option<InputOverride>,
    },
    DuplicateSequenceWithMaster {
        sequence_id: String,
        name: String,
        intent: ColourIntent,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        graphics_white_nits: Option<u32>,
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
    AddSequence {
        name: String,
        fps_num: u32,
        fps_den: u32,
        width: u32,
        height: u32,
    },
    DuplicateSequence {
        sequence_id: String,
        name: String,
    },
    RenameSequence {
        sequence_id: String,
        name: String,
    },
    RemoveSequence {
        sequence_id: String,
    },
    SwitchSequence {
        sequence_id: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum TimelineEdit {
    SetSequenceMaster {
        intent: ColourIntent,
    },
    SetGraphicsWhite {
        nits: u32,
    },
    ConfirmAutomaticMaster {
        clip_id: String,
    },
    SetClipInput {
        clip_id: String,
        #[serde(default)]
        input: Option<InputOverride>,
    },
    SetPreMapping {
        clip_id: String,
        mapping: PreMapping,
    },
    SetSequenceRate {
        fps_num: u32,
        fps_den: u32,
    },
    SetSequenceRaster {
        width: u32,
        height: u32,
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
        commands: Vec<TimelineEdit>,
    },
    RecordVoiceover {
        clip_id: Option<String>,
        anchor_us: Us,
        measured_us: Option<Us>,
        estimated_us: Us,
        track_name: String,
        media: Box<Media>,
    },
    SelectVoiceoverTake {
        clip_id: String,
        media_id: String,
    },
    DeleteVoiceoverTake {
        clip_id: String,
        media_id: String,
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
    MoveClips {
        moves: Vec<ClipMove>,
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
    SetClipReverse {
        clip_id: String,
        reversed: bool,
    },
    SetBackgroundMatte {
        clip_id: String,
        matte: Option<BackgroundMatte>,
    },
    SetSpeedKey {
        clip_id: String,
        timeline_us: Us,
        speed: f32,
        preset: EasePreset,
    },
    RemoveSpeedKey {
        clip_id: String,
        timeline_us: Us,
    },
    ClearSpeedKeys {
        clip_id: String,
    },
    SetClipConform {
        clip_id: String,
        mode: ConformMode,
    },
    SetSourceProfile {
        clip_id: String,
        profile: SourceProfile,
    },
    SetLutKind {
        clip_id: String,
        kind: LutKind,
    },
    SetLutColourSpace {
        clip_id: String,
        space: LutColourSpace,
    },
    SetClipEnabled {
        clip_id: String,
        enabled: bool,
    },
    AddMarker {
        marker: Marker,
    },
    AddMarkers {
        markers: Vec<Marker>,
    },
    UpdateMarker {
        marker: Marker,
    },
    RemoveMarker {
        marker_id: String,
    },
}
