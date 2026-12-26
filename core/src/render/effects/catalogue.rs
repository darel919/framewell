use super::usage::{
    has_chroma_key, has_curve, has_fade, has_geometry, has_grade, has_grain, has_lut, has_mask,
    has_opacity, has_transition,
};
use crate::model::Clip;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Geometry,
    ChromaKey,
    Grade,
    Curve,
    Lut,
    Mask,
    Grain,
    Transition,
    Opacity,
    Fade,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parameter {
    pub id: &'static str,
    pub label: &'static str,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub default: f32,
    pub keyframeable: bool,
}

#[derive(Debug, Clone)]
pub struct Effect {
    pub id: &'static str,
    pub version: u32,
    pub slot: Slot,
    pub parameters: Vec<Parameter>,
    pub in_use: fn(&Clip) -> bool,
}

const fn control(
    id: &'static str,
    label: &'static str,
    range: (f32, f32),
    step: f32,
    default: f32,
) -> Parameter {
    Parameter {
        id,
        label,
        min: range.0,
        max: range.1,
        step,
        default,
        keyframeable: false,
    }
}

const fn animatable(
    id: &'static str,
    label: &'static str,
    range: (f32, f32),
    step: f32,
    default: f32,
) -> Parameter {
    Parameter {
        keyframeable: true,
        ..control(id, label, range, step, default)
    }
}

fn effect(
    id: &'static str,
    slot: Slot,
    in_use: fn(&Clip) -> bool,
    parameters: Vec<Parameter>,
) -> Effect {
    Effect {
        id,
        version: 1,
        slot,
        parameters,
        in_use,
    }
}

pub fn builtin_effects() -> Vec<Effect> {
    vec![
        grade(),
        curve(),
        lut(),
        chroma_key(),
        mask(),
        grain(),
        geometry(),
        opacity(),
        fade(),
        transition(),
    ]
}

fn geometry() -> Effect {
    effect(
        "geometry",
        Slot::Geometry,
        has_geometry,
        vec![
            animatable("x", "Position X", (-1.0, 1.0), 0.01, 0.0),
            animatable("y", "Position Y", (-1.0, 1.0), 0.01, 0.0),
            animatable("scale", "Scale", (0.1, 4.0), 0.01, 1.0),
            animatable("rotation", "Rotation", (-180.0, 180.0), 0.01, 0.0),
            animatable("cropLeft", "Crop left", (0.0, 0.5), 0.01, 0.0),
            animatable("cropTop", "Crop top", (0.0, 0.5), 0.01, 0.0),
            animatable("cropRight", "Crop right", (0.0, 0.5), 0.01, 0.0),
            animatable("cropBottom", "Crop bottom", (0.0, 0.5), 0.01, 0.0),
        ],
    )
}

fn opacity() -> Effect {
    effect(
        "opacity",
        Slot::Opacity,
        has_opacity,
        vec![animatable("opacity", "Opacity", (0.0, 1.0), 0.01, 1.0)],
    )
}

fn chroma_key() -> Effect {
    effect(
        "chromaKey",
        Slot::ChromaKey,
        has_chroma_key,
        vec![
            control("similarity", "Similarity", (0.0, 1.0), 0.01, 0.4),
            control("smoothness", "Smoothness", (0.0, 1.0), 0.01, 0.1),
            control("spill", "Spill", (0.0, 1.0), 0.01, 0.2),
        ],
    )
}

fn grade() -> Effect {
    effect(
        "grade",
        Slot::Grade,
        has_grade,
        vec![
            control("saturation", "Saturation", (0.0, 2.0), 0.01, 1.0),
            control("hueDegrees", "Hue (°)", (-180.0, 180.0), 1.0, 0.0),
            control("lightness", "Lightness", (-0.5, 0.5), 0.01, 0.0),
        ],
    )
}

fn curve() -> Effect {
    effect("curve", Slot::Curve, has_curve, Vec::new())
}

fn lut() -> Effect {
    effect(
        "lut",
        Slot::Lut,
        has_lut,
        vec![control(
            "lutIntensity",
            "LUT intensity",
            (0.0, 1.0),
            0.01,
            1.0,
        )],
    )
}

fn mask() -> Effect {
    effect(
        "mask",
        Slot::Mask,
        has_mask,
        vec![
            control("centerX", "Centre X", (0.0, 1.0), 0.01, 0.5),
            control("centerY", "Centre Y", (0.0, 1.0), 0.01, 0.5),
            control("width", "Width", (0.01, 1.0), 0.01, 0.5),
            control("height", "Height", (0.01, 1.0), 0.01, 0.5),
            control("rotation", "Rotation (°)", (-180.0, 180.0), 1.0, 0.0),
            control("feather", "Feather", (0.0, 1.0), 0.01, 0.0),
        ],
    )
}

fn grain() -> Effect {
    effect(
        "grain",
        Slot::Grain,
        has_grain,
        vec![
            control("amount", "Grain amount", (0.0, 1.0), 0.01, 0.5),
            control("size", "Grain size", (0.5, 3.0), 0.01, 1.0),
            control("chroma", "Grain color", (0.0, 1.0), 0.01, 0.5),
        ],
    )
}

fn fade() -> Effect {
    effect("fade", Slot::Fade, has_fade, Vec::new())
}

fn transition() -> Effect {
    effect("transition", Slot::Transition, has_transition, Vec::new())
}
