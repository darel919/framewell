use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ClipKind {
    #[default]
    Media,
    Title,
    Adjustment,
    Caption,
    Generator,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ConformMode {
    #[default]
    RealTime,
    InterpretAtSequenceRate,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Clip {
    pub id: String,
    pub kind: ClipKind,
    pub media_id: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "is_enabled")]
    pub enabled: bool,
    pub start_us: Us,
    pub duration_us: Us,
    pub source_in_us: Us,
    pub speed: f32,
    #[serde(skip_serializing_if = "is_false")]
    pub reversed: bool,
    pub conform_mode: ConformMode,
    pub speed_before_conform: Option<f32>,
    pub smooth_retime: bool,
    pub preserve_pitch: bool,
    pub gain_db: f32,
    pub pan: f32,
    pub fade_in_us: Us,
    pub fade_out_us: Us,
    pub link_id: Option<String>,
    pub detached_audio: bool,
    pub transform: Transform,
    pub color: ColorGrade,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grade_domain: Option<GradeDomain>,
    pub lut_path: Option<String>,
    pub lut_intensity: f32,
    #[serde(skip_serializing_if = "LutKind::is_look")]
    pub lut_kind: LutKind,
    #[serde(skip_serializing_if = "LutColourSpace::is_rec709")]
    pub lut_colour_space: LutColourSpace,
    #[serde(skip_serializing_if = "SourceProfile::is_auto")]
    pub source_profile: SourceProfile,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_override: Option<InputOverride>,
    #[serde(skip_serializing_if = "PreMapping::is_default")]
    pub pre_mapping: PreMapping,
    pub film_grain: Option<FilmGrain>,
    pub chroma_key: Option<ChromaKey>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_matte: Option<BackgroundMatte>,
    pub mask: Option<GradeMask>,
    pub blend_mode: BlendMode,
    pub transition_in: Option<Transition>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition_out: Option<Transition>,
    pub text: Option<TextStyle>,
    pub generator: Option<Generator>,
    pub audio_effects: Vec<AudioEffect>,
    pub keyframes: BTreeMap<String, Vec<Keyframe>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub speed_keys: Vec<Keyframe>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stabilisation: Option<Stabilisation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voiceover: Option<VoiceoverTakes>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Stabilisation {
    pub previous: BTreeMap<String, Vec<Keyframe>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub applied: BTreeMap<String, Vec<Keyframe>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BackgroundMatte {
    pub source_key: String,
    pub mask_digest: String,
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
            enabled: true,
            start_us: 0,
            duration_us: 0,
            source_in_us: 0,
            speed: 1.0,
            reversed: false,
            conform_mode: ConformMode::RealTime,
            speed_before_conform: None,
            smooth_retime: false,
            preserve_pitch: true,
            gain_db: 0.0,
            pan: 0.0,
            fade_in_us: 0,
            fade_out_us: 0,
            link_id: None,
            detached_audio: false,
            transform: Transform::default(),
            color: ColorGrade::default(),
            grade_domain: None,
            lut_path: None,
            lut_intensity: 1.0,
            lut_kind: LutKind::Look,
            lut_colour_space: LutColourSpace::Rec709,
            source_profile: SourceProfile::Auto,
            input_override: None,
            pre_mapping: PreMapping::default(),
            film_grain: None,
            chroma_key: None,
            background_matte: None,
            mask: None,
            blend_mode: BlendMode::Normal,
            transition_in: None,
            transition_out: None,
            text: None,
            generator: None,
            audio_effects: Vec::new(),
            keyframes: BTreeMap::new(),
            speed_keys: Vec::new(),
            stabilisation: None,
            voiceover: None,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GradeDomain {
    Legacy,
    Managed,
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
    pub auto: Option<AutoCorrection>,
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
            auto: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct AutoCorrection {
    pub lift: [f32; 3],
    pub gamma: [f32; 3],
    pub gain: [f32; 3],
}

impl Default for AutoCorrection {
    fn default() -> Self {
        Self {
            lift: [0.0; 3],
            gamma: [1.0; 3],
            gain: [1.0; 3],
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
    #[serde(skip_serializing_if = "is_false")]
    pub outgoing: bool,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub parameters: BTreeMap<String, f32>,
}

fn is_false(value: &bool) -> bool {
    !value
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

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum GeneratorPattern {
    #[default]
    ColorBars75,
    ColorBars100,
    GrayRamp,
    Pluge,
    Solid,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Generator {
    pub pattern: GeneratorPattern,
    pub color_argb: u32,
    #[serde(skip_serializing_if = "is_false")]
    pub reference_tone: bool,
}

impl Default for Generator {
    fn default() -> Self {
        Self {
            pattern: GeneratorPattern::default(),
            color_argb: 0xFF80_8080,
            reference_tone: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Easing {
    #[default]
    Bezier,
    Hold,
}

impl Easing {
    fn is_bezier(&self) -> bool {
        matches!(self, Self::Bezier)
    }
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
    #[serde(skip_serializing_if = "Easing::is_bezier")]
    pub out_easing: Easing,
}
