use super::grain::apply_grain;
use super::layer::{Layer, Output};
use super::sample::sample;
use super::transition::{ActiveTransition, progress_at};
use crate::model::{BlendMode, Clip, Us};
use crate::render::Lut3d;
use crate::render::grade::grade_pixel;
use crate::render::grain::GrainAtlas;
use crate::render::key::key_pixel;
use crate::render::plan::grain::{GrainPlan, grain_plan};
use crate::render::plan::mask::coverage;
use crate::render::transform::{Canvas, output_to_source};

pub struct Shading<'a> {
    pub output: Output,
    pub grain: &'a GrainAtlas,
    pub grain_layers: &'a [f32],
}

pub struct Prepared<'a> {
    layer: Layer<'a>,
    canvas: Canvas,
    grain: Option<GrainPlan>,
    outgoing: Option<ActiveTransition>,
}

impl<'a> Prepared<'a> {
    pub fn new(layer: Layer<'a>, output: Output) -> Self {
        let canvas = Canvas {
            input_aspect: layer.source.width() as f32 / layer.source.height() as f32,
            output_aspect: output.width as f32 / output.height as f32,
        };
        let grain = grain_plan(layer.clip.film_grain.as_ref(), output.height as Us);
        let outgoing = outgoing_transition(layer.clip, output.time_us);
        Self {
            layer,
            canvas,
            grain,
            outgoing,
        }
    }

    pub fn blend_mode(&self) -> BlendMode {
        self.layer.clip.blend_mode
    }

    fn transitions(&self) -> [Option<ActiveTransition>; 2] {
        [self.layer.transition, self.outgoing]
    }
}

fn outgoing_transition(clip: &Clip, time_us: Us) -> Option<ActiveTransition> {
    clip.transition_out
        .as_ref()
        .map(|transition| ActiveTransition {
            kind: transition.kind,
            progress: progress_at(Some(transition.duration_us), clip.end_us() - time_us),
        })
}

pub fn pixel(prepared: &Prepared<'_>, shading: &Shading<'_>, x: usize, y: usize) -> [f32; 4] {
    let clip = prepared.layer.clip;
    let point = output_point(x, y, shading.output);
    let Some(uv) = output_to_source(point, &clip.transform, prepared.canvas) else {
        return [0.0; 4];
    };
    let texel = sample(prepared.layer.source, uv);
    let keyed = clip
        .chroma_key
        .as_ref()
        .map_or(texel, |key| key_pixel(texel, key));
    let ungraded = clamp_unit([keyed[0], keyed[1], keyed[2]]);
    let graded = grade_stage(ungraded, clip, prepared.layer.lut);
    let covered = clip.mask.as_ref().map_or(1.0, |mask| {
        coverage(mask, uv[0], uv[1], prepared.canvas.input_aspect)
    });
    let mut color = mix(ungraded, graded, covered);
    if let Some(plan) = &prepared.grain {
        let fragment = fragment_coord(x, y, shading.output.height);
        color = apply_grain(color, fragment, plan, shading.grain_layers, shading.grain);
    }
    let alpha = keyed[3] * clip.transform.opacity;
    let coordinate_x = (x as f32 + 0.5) / shading.output.width as f32;
    let (color, alpha) = prepared
        .transitions()
        .into_iter()
        .flatten()
        .fold((color, alpha), |(color, alpha), transition| {
            transition.apply(color, alpha, coordinate_x)
        });
    [color[0], color[1], color[2], alpha]
}

fn grade_stage(rgb: [f32; 3], clip: &Clip, lut: Option<&Lut3d>) -> [f32; 3] {
    let graded = grade_pixel(rgb, &clip.color);
    match lut {
        Some(lut) => mix(
            graded,
            lut.apply(graded),
            clip.lut_intensity.clamp(0.0, 1.0),
        ),
        None => graded,
    }
}

fn output_point(x: usize, y: usize, output: Output) -> [f32; 2] {
    let aspect = output.width as f32 / output.height as f32;
    let ndc_x = (x as f32 + 0.5) / output.width as f32 * 2.0 - 1.0;
    let ndc_y = 1.0 - (y as f32 + 0.5) / output.height as f32 * 2.0;
    [ndc_x * aspect, ndc_y]
}

fn fragment_coord(x: usize, y: usize, height: usize) -> [f32; 2] {
    [x as f32 + 0.5, height as f32 - (y as f32 + 0.5)]
}

fn clamp_unit(rgb: [f32; 3]) -> [f32; 3] {
    rgb.map(|channel| channel.clamp(0.0, 1.0))
}

fn mix(from: [f32; 3], to: [f32; 3], amount: f32) -> [f32; 3] {
    std::array::from_fn(|channel| from[channel] + (to[channel] - from[channel]) * amount)
}
