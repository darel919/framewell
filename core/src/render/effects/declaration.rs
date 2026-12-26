use crate::model::Clip;
use crate::render::gles::shaders::Shader;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parameter {
    pub id: &'static str,
    pub label_key: &'static str,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub decimals: u8,
    pub default: f32,
    pub keyframeable: bool,
}

#[derive(Debug, Clone)]
pub struct Effect {
    pub id: &'static str,
    pub version: u32,
    pub parameters: Vec<Parameter>,
    pub in_use: fn(&Clip) -> bool,
    pub pass: fn(&Clip) -> Option<Shader>,
}

impl Effect {
    pub fn new(
        id: &'static str,
        in_use: fn(&Clip) -> bool,
        pass: fn(&Clip) -> Option<Shader>,
        parameters: Vec<Parameter>,
    ) -> Self {
        Self {
            id,
            version: 1,
            parameters,
            in_use,
            pass,
        }
    }
}

pub const fn control(
    id: &'static str,
    label_key: &'static str,
    range: (f32, f32),
    step: f32,
    decimals: u8,
    default: f32,
) -> Parameter {
    Parameter {
        id,
        label_key,
        min: range.0,
        max: range.1,
        step,
        decimals,
        default,
        keyframeable: false,
    }
}

pub const fn animatable(
    id: &'static str,
    label_key: &'static str,
    range: (f32, f32),
    step: f32,
    decimals: u8,
    default: f32,
) -> Parameter {
    Parameter {
        keyframeable: true,
        ..control(id, label_key, range, step, decimals, default)
    }
}
