use super::pattern::SIZE;
use crate::compositor::{ActiveTransition, Domain, Frame, Layer, Output, compose};
use crate::model::{Clip, Transform};
use crate::render::Lut3d;
use crate::render::grain::GrainAtlas;
use std::sync::OnceLock;

pub struct SceneLayer {
    source: Frame,
    clip: Clip,
    gpu_clip: Clip,
    lut: Option<Lut3d>,
    transition: Option<ActiveTransition>,
}

pub struct Scene {
    layers: Vec<SceneLayer>,
    output: Output,
    gpu_output: Output,
}

impl Scene {
    pub fn software(&self) -> Frame {
        static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
        let layers: Vec<_> = self
            .layers
            .iter()
            .map(|layer| Layer {
                source: &layer.source,
                clip: &layer.clip,
                lut: layer.lut.as_ref(),
                transition: layer.transition,
            })
            .collect();
        compose(
            &layers,
            self.output,
            ATLAS.get_or_init(GrainAtlas::generate),
        )
    }

    pub fn lut(&self) -> Option<&Lut3d> {
        self.layers.iter().find_map(|layer| layer.lut.as_ref())
    }

    pub fn gpu_plan(&self) -> Result<crate::render::gles::FramePlan<'_>, &'static str> {
        use crate::render::gles::{FramePlan, Input, Layer};
        if self
            .layers
            .iter()
            .filter(|layer| layer.lut.is_some())
            .count()
            > 1
        {
            return Err("multiple LUTs cannot be preloaded for one scene");
        }
        if self
            .layers
            .iter()
            .filter(|layer| layer.transition.is_some())
            .count()
            > 1
        {
            return Err("multiple explicit transitions cannot share one frame time");
        }
        let layers = self
            .layers
            .iter()
            .map(|layer| {
                let pixels = (0..SIZE)
                    .flat_map(|y| {
                        (0..SIZE).map(move |x| {
                            let [r, g, b, a] = layer
                                .source
                                .pixel(x, y)
                                .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
                            i32::from_be_bytes([a, r, g, b])
                        })
                    })
                    .collect();
                Layer {
                    clip: &layer.gpu_clip,
                    input: Input::Text { scale: 1.0, pixels },
                }
            })
            .collect();
        Ok(FramePlan {
            output: self.gpu_output,
            required: self.layers.iter().map(|layer| &layer.gpu_clip).collect(),
            layers,
            effects: true,
        })
    }
}

pub fn render(layers: &[Layer<'_>], time_us: i64) -> Scene {
    Scene {
        output: Output {
            width: SIZE,
            height: SIZE,
            time_us,
            domain: Domain::Display,
            graphics_white_nits: crate::model::DEFAULT_GRAPHICS_WHITE_NITS,
        },
        gpu_output: Output {
            width: SIZE,
            height: SIZE,
            domain: Domain::Display,
            graphics_white_nits: crate::model::DEFAULT_GRAPHICS_WHITE_NITS,
            time_us: layers
                .iter()
                .find_map(|layer| {
                    layer
                        .transition
                        .map(|transition| (transition.progress * 1_000_000.0) as i64)
                })
                .unwrap_or(time_us),
        },
        layers: layers
            .iter()
            .map(|layer| SceneLayer {
                source: layer.source.clone(),
                clip: layer.clip.clone(),
                gpu_clip: gpu_clip(layer),
                lut: layer.lut.cloned(),
                transition: layer.transition,
            })
            .collect(),
    }
}

pub fn layer<'a>(source: &'a Frame, clip: &'a Clip) -> Layer<'a> {
    Layer {
        source,
        clip,
        lut: None,
        transition: None,
    }
}

pub fn with_opacity(opacity: f32) -> Clip {
    Clip {
        transform: Transform {
            opacity,
            ..Transform::default()
        },
        ..Clip::default()
    }
}

fn gpu_clip(layer: &Layer<'_>) -> Clip {
    let mut clip = layer.clip.clone();
    if let Some(transition) = layer.transition {
        clip.transition_in = Some(crate::model::Transition {
            kind: transition.kind,
            duration_us: 1_000_000,
            ..crate::model::Transition::default()
        });
    }
    if layer.lut.is_some() {
        clip.lut_path = Some(String::new());
    }
    clip
}
