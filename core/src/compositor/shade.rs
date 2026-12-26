use super::grain::apply_grain;
use super::layer::{Layer, Output};
use super::motion::sampled_transform;
use super::sample::sample;
use super::transition::{ActiveTransition, fade_gain, progress_at};
use crate::color::input::to_rec709;
use crate::color::source::resolve;
use crate::model::{BlendMode, Clip, SourceProfile, Transform, Us};
use crate::render::Lut3d;
use crate::render::grade::{grade_with_curve, prepared_curve};
use crate::render::grain::GrainAtlas;
use crate::render::key::key_pixel;
use crate::render::plan::colour::{InputStage, input_stage, look_intensity};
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
    transform: Transform,
    profile: SourceProfile,
    curve: Option<[f32; 256]>,
    input: InputStage,
    look: f32,
    fade: f32,
    grain: Option<GrainPlan>,
    outgoing: Option<ActiveTransition>,
}

impl<'a> Prepared<'a> {
    pub fn new(layer: Layer<'a>, output: Output) -> Self {
        let canvas = Canvas {
            input_aspect: layer.source.width() as f32 / layer.source.height() as f32,
            output_aspect: output.width as f32 / output.height as f32,
        };
        let transform = sampled_transform(layer.clip, output.time_us - layer.clip.start_us);
        let profile = resolve(layer.clip.source_profile, layer.source.colour());
        let input = input_stage(layer.clip);
        let look = look_intensity(layer.clip.lut_kind, layer.clip.lut_intensity);
        let grain = grain_plan(layer.clip.film_grain.as_ref(), output.height as Us);
        let outgoing = outgoing_transition(layer.clip, output.time_us);
        Self {
            layer,
            canvas,
            transform,
            profile,
            curve: prepared_curve(&layer.clip.color),
            input,
            look,
            fade: fade_gain(layer.clip, output.time_us),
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
    let Some(uv) = output_to_source(point, &prepared.transform, prepared.canvas) else {
        return [0.0; 4];
    };
    let texel = input_texel(prepared, sample(prepared.layer.source, uv));
    let keyed = clip
        .chroma_key
        .as_ref()
        .map_or(texel, |key| key_pixel(texel, key));
    let ungraded = clamp_unit([keyed[0], keyed[1], keyed[2]]);
    let graded = grade_stage(ungraded, prepared);
    let covered = clip.mask.as_ref().map_or(1.0, |mask| {
        coverage(mask, uv[0], uv[1], prepared.canvas.input_aspect)
    });
    let mut color = mix(ungraded, graded, covered);
    if let Some(plan) = &prepared.grain {
        let fragment = fragment_coord(x, y, shading.output.height);
        color = apply_grain(color, fragment, plan, shading.grain_layers, shading.grain);
    }
    let alpha = keyed[3] * prepared.transform.opacity * prepared.fade;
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

fn input_texel(prepared: &Prepared<'_>, texel: [f32; 4]) -> [f32; 4] {
    match (prepared.input, prepared.layer.lut) {
        (InputStage::BuiltIn, _) => to_rec709(prepared.profile, texel),
        (InputStage::ConversionLut, Some(lut)) => convert_with_lut(texel, lut),
        _ => texel,
    }
}

fn convert_with_lut([red, green, blue, alpha]: [f32; 4], lut: &Lut3d) -> [f32; 4] {
    let [red, green, blue] = lut.apply([red, green, blue]);
    [red, green, blue, alpha]
}

fn grade_stage(rgb: [f32; 3], prepared: &Prepared<'_>) -> [f32; 3] {
    let graded = grade_with_curve(rgb, &prepared.layer.clip.color, prepared.curve.as_ref());
    match prepared.layer.lut {
        Some(lut) if prepared.look > 0.0 => mix(graded, lut.apply(graded), prepared.look),
        _ => graded,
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
