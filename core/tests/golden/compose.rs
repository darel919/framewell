use super::pattern::SIZE;
use framewell_core::compositor::{Domain, Frame, Layer, Output, compose};
use framewell_core::model::{Clip, Transform};
use framewell_core::render::grain::GrainAtlas;
use std::sync::OnceLock;

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

pub fn render(layers: &[Layer<'_>], time_us: i64) -> Frame {
    let output = Output {
        width: SIZE,
        height: SIZE,
        time_us,
        domain: Domain::Display,
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    };
    compose(layers, output, atlas())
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
