use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const FORMAT_VERSION: u32 = 1;

pub type Us = i64;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Project {
    pub format_version: u32,
    pub id: String,
    pub name: String,
    pub fps_num: u32,
    pub fps_den: u32,
    pub width: u32,
    pub height: u32,
    pub media: Vec<Media>,
    pub bins: Vec<Bin>,
    pub tracks: Vec<Track>,
    pub markers: Vec<Marker>,
    pub next_id: u64,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            format_version: FORMAT_VERSION,
            id: String::new(),
            name: "Untitled".into(),
            fps_num: 30,
            fps_den: 1,
            width: 1920,
            height: 1080,
            media: Vec::new(),
            bins: Vec::new(),
            tracks: Vec::new(),
            markers: Vec::new(),
            next_id: 1,
        }
    }
}

impl Project {
    pub fn alloc_id(&mut self, prefix: &str) -> String {
        let id = format!("{prefix}{}", self.next_id);
        self.next_id += 1;
        id
    }

    pub fn duration_us(&self) -> Us {
        self.tracks
            .iter()
            .flat_map(|t| &t.clips)
            .map(Clip::end_us)
            .max()
            .unwrap_or(0)
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum MediaKind {
    #[default]
    Video,
    Audio,
    Image,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Media {
    pub id: String,
    pub uri: String,
    pub name: String,
    pub kind: MediaKind,
    pub duration_us: Us,
    pub size_bytes: u64,
    pub modified_ms: i64,
    pub edge_hash: String,
    pub width: u32,
    pub height: u32,
    pub has_audio: bool,
    pub proxy_path: Option<String>,
    pub offline: bool,
    pub bin_id: Option<String>,
    pub keywords: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Bin {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub smart_query: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TrackKind {
    #[default]
    Video,
    Audio,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TrackRole {
    #[default]
    None,
    Narration,
    Dialogue,
    Music,
    Effects,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Ducking {
    pub source_track_id: String,
    pub threshold_db: f32,
    pub amount_db: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
}

impl Default for Ducking {
    fn default() -> Self {
        Self {
            source_track_id: String::new(),
            threshold_db: -30.0,
            amount_db: -12.0,
            attack_ms: 80.0,
            release_ms: 400.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Track {
    pub id: String,
    pub name: String,
    pub kind: TrackKind,
    pub role: TrackRole,
    pub locked: bool,
    pub solo: bool,
    pub mute: bool,
    pub gain_db: f32,
    pub pan: f32,
    pub height: u32,
    pub ducking: Option<Ducking>,
    pub effects: Vec<AudioEffect>,
    pub clips: Vec<Clip>,
}

impl Default for Track {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            kind: TrackKind::Video,
            role: TrackRole::None,
            locked: false,
            solo: false,
            mute: false,
            gain_db: 0.0,
            pan: 0.0,
            height: 64,
            ducking: None,
            effects: Vec::new(),
            clips: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ClipKind {
    #[default]
    Media,
    Title,
    Adjustment,
    Caption,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Clip {
    pub id: String,
    pub kind: ClipKind,
    pub media_id: Option<String>,
    pub name: String,
    pub start_us: Us,
    pub duration_us: Us,
    pub source_in_us: Us,
    pub speed: f32,
    pub smooth_retime: bool,
    pub preserve_pitch: bool,
    pub gain_db: f32,
    pub pan: f32,
    pub fade_in_us: Us,
    pub fade_out_us: Us,
    pub link_id: Option<String>,
    pub transform: Transform,
    pub color: ColorGrade,
    pub lut_path: Option<String>,
    pub lut_intensity: f32,
    pub film_grain: Option<FilmGrain>,
    pub chroma_key: Option<ChromaKey>,
    pub blend_mode: BlendMode,
    pub transition_in: Option<Transition>,
    pub text: Option<TextStyle>,
    pub audio_effects: Vec<AudioEffect>,
    pub keyframes: BTreeMap<String, Vec<Keyframe>>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct FilmGrain {
    pub amount: f32,
    pub size: f32,
    pub chroma: f32,
}

impl Default for FilmGrain {
    fn default() -> Self {
        Self {
            amount: 0.5,
            size: 1.0,
            chroma: 0.5,
        }
    }
}

impl Default for Clip {
    fn default() -> Self {
        Self {
            id: String::new(),
            kind: ClipKind::Media,
            media_id: None,
            name: String::new(),
            start_us: 0,
            duration_us: 0,
            source_in_us: 0,
            speed: 1.0,
            smooth_retime: false,
            preserve_pitch: true,
            gain_db: 0.0,
            pan: 0.0,
            fade_in_us: 0,
            fade_out_us: 0,
            link_id: None,
            transform: Transform::default(),
            color: ColorGrade::default(),
            lut_path: None,
            lut_intensity: 1.0,
            film_grain: None,
            chroma_key: None,
            blend_mode: BlendMode::Normal,
            transition_in: None,
            text: None,
            audio_effects: Vec::new(),
            keyframes: BTreeMap::new(),
        }
    }
}

impl Clip {
    pub fn end_us(&self) -> Us {
        self.start_us + self.duration_us
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Transform {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub rotation: f32,
    pub crop_left: f32,
    pub crop_top: f32,
    pub crop_right: f32,
    pub crop_bottom: f32,
    pub opacity: f32,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            scale: 1.0,
            rotation: 0.0,
            crop_left: 0.0,
            crop_top: 0.0,
            crop_right: 0.0,
            crop_bottom: 0.0,
            opacity: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct ColorGrade {
    pub lift: [f32; 3],
    pub gamma: [f32; 3],
    pub gain: [f32; 3],
    pub saturation: f32,
    pub hue_degrees: f32,
    pub lightness: f32,
    pub curve: Vec<[f32; 2]>,
}

impl Default for ColorGrade {
    fn default() -> Self {
        Self {
            lift: [0.0; 3],
            gamma: [1.0; 3],
            gain: [1.0; 3],
            saturation: 1.0,
            hue_degrees: 0.0,
            lightness: 0.0,
            curve: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct ChromaKey {
    pub color: [f32; 3],
    pub similarity: f32,
    pub smoothness: f32,
    pub spill: f32,
}

impl Default for ChromaKey {
    fn default() -> Self {
        Self {
            color: [0.0, 1.0, 0.0],
            similarity: 0.4,
            smoothness: 0.1,
            spill: 0.2,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum BlendMode {
    #[default]
    Normal,
    Add,
    Multiply,
    Screen,
    Overlay,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TransitionKind {
    #[default]
    FadeFromBlack,
    CrossDissolve,
    Wipe,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Transition {
    pub kind: TransitionKind,
    pub duration_us: Us,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct TextStyle {
    pub content: String,
    pub size: f32,
    pub color_argb: u32,
    pub background_argb: u32,
    pub bold: bool,
    pub x: f32,
    pub y: f32,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            content: String::new(),
            size: 64.0,
            color_argb: 0xFFFF_FFFF,
            background_argb: 0,
            bold: false,
            x: 0.0,
            y: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AudioEffect {
    Eq {
        low_db: f32,
        mid_db: f32,
        high_db: f32,
    },
    Compressor {
        threshold_db: f32,
        ratio: f32,
        attack_ms: f32,
        release_ms: f32,
        makeup_db: f32,
    },
    Reverb {
        room: f32,
        mix: f32,
    },
    Delay {
        time_ms: f32,
        feedback: f32,
        mix: f32,
    },
    Chorus {
        rate_hz: f32,
        depth_ms: f32,
        mix: f32,
    },
    Flanger {
        rate_hz: f32,
        depth_ms: f32,
        feedback: f32,
        mix: f32,
    },
    Distortion {
        drive: f32,
        mix: f32,
    },
    Denoise {
        tonal_hz: f32,
        rumble_cutoff_hz: f32,
    },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Keyframe {
    pub time_us: Us,
    pub value: f32,
    pub out_x: f32,
    pub out_y: f32,
    pub in_x: f32,
    pub in_y: f32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Marker {
    pub id: String,
    pub time_us: Us,
    pub name: String,
    pub color_argb: u32,
}
