use super::frame::Gamut;
use super::grain::apply_grain;
use super::layer::{Domain, Layer, Output};
use super::motion::sampled_transform;
use super::sample::sample;
use super::signal::{InputWarnings, inspect};
use super::transition::{ActiveTransition, fade_gain, progress_at};
use crate::color::gamut::{Rgb, apply, display_p3_to_rec709, rec709_to_rec2020, rec2020_to_rec709};
use crate::color::input::to_rec709;
use crate::color::master::{Contributor, Master, convert_in_space, look_in_space, to_composite};
use crate::color::rec709::{eotf, oetf, srgb_eotf};
use crate::color::source::resolve;
use crate::model::{BlendMode, Clip, ClipKind, SourceProfile, Transform, Us};
use crate::render::Lut3d;
use crate::render::fault::stage::{
    APPLE_LOG2, CHROMA_KEY, CONVERSION_LUT, CURVE, FADE, GEOMETRY, GRADE, GRAIN, LUT, MASK,
    OPACITY, TRANSITION,
};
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
    domain: Domain,
    source_contributor: Contributor,
    contributor: Contributor,
    graphics_white_scale: f64,
    look_white_nits: f64,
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
        let source_contributor = contributor_of(output.domain, profile, &layer);
        let contributor = output_contributor(source_contributor, input, &layer);
        let graphics_white_scale = output.graphics_white_scale(contributor);
        let look_white_nits = output.look_white_nits(contributor);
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
            domain: output.domain,
            source_contributor,
            contributor,
            graphics_white_scale,
            look_white_nits,
        }
    }

    pub fn blend_mode(&self) -> BlendMode {
        self.layer.clip.blend_mode
    }

    pub fn is_adjustment(&self) -> bool {
        self.layer.clip.kind == ClipKind::Adjustment
    }

    pub fn applied_stages(&self) -> Vec<&'static str> {
        let clip = self.layer.clip;
        let mut stages = vec![GEOMETRY, OPACITY, GRADE, FADE];
        if self.input == InputStage::BuiltIn {
            stages.push(APPLE_LOG2);
        }
        if self.input == InputStage::ConversionLut && self.layer.lut.is_some() {
            stages.push(CONVERSION_LUT);
        }
        if self.curve.is_some() {
            stages.push(CURVE);
        }
        if self.look > 0.0 && self.layer.lut.is_some() {
            stages.push(LUT);
        }
        if clip.chroma_key.is_some() {
            stages.push(CHROMA_KEY);
        }
        if clip.mask.is_some() {
            stages.push(MASK);
        }
        if self.grain.is_some() {
            stages.push(GRAIN);
        }
        if self.transitions().iter().any(Option::is_some) {
            stages.push(TRANSITION);
        }
        stages
    }

    fn transitions(&self) -> [Option<ActiveTransition>; 2] {
        [self.layer.transition, self.outgoing]
    }
}

fn contributor_of(domain: Domain, profile: SourceProfile, layer: &Layer<'_>) -> Contributor {
    let Domain::Mastered(master) = domain else {
        return match layer.source.still_gamut() {
            Some(Gamut::DisplayP3) => Contributor::DisplayP3,
            _ => Contributor::Sdr,
        };
    };
    match layer.clip.kind {
        ClipKind::Adjustment => Contributor::Composite,
        ClipKind::Title | ClipKind::Caption if master.is_hdr() => Contributor::Srgb,
        ClipKind::Title | ClipKind::Caption | ClipKind::Generator => Contributor::Sdr,
        ClipKind::Media => media_contributor(master, profile, layer),
    }
}

fn output_contributor(source: Contributor, input: InputStage, layer: &Layer<'_>) -> Contributor {
    let converts = input == InputStage::ConversionLut && layer.lut.is_some();
    if converts && layer.clip.kind == ClipKind::Media && !source.is_encoded() {
        Contributor::of_lut_space(layer.clip.lut_colour_space)
    } else {
        source
    }
}

fn media_contributor(master: Master, profile: SourceProfile, layer: &Layer<'_>) -> Contributor {
    match layer.source.still_gamut() {
        Some(Gamut::DisplayP3) => Contributor::DisplayP3,
        Some(Gamut::Rec709) if master.is_hdr() => Contributor::Srgb,
        Some(Gamut::Rec709) => Contributor::Sdr,
        None => match profile {
            SourceProfile::Pq => Contributor::Pq,
            SourceProfile::Hlg => Contributor::Hlg,
            _ => Contributor::Sdr,
        },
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
    pixel_with_input(prepared, shading, x, y, |_, _, _| {})
}

pub(super) fn diagnostic_pixel(
    prepared: &Prepared<'_>,
    shading: &Shading<'_>,
    x: usize,
    y: usize,
    warnings: &mut InputWarnings,
) -> [f32; 4] {
    pixel_with_input(prepared, shading, x, y, |source, input, alpha| {
        let clip = prepared.layer.clip;
        let adjustment = clip.kind == ClipKind::Adjustment;
        if alpha <= 0.0 || adjustment {
            return;
        }
        let rgb = |[red, green, blue, _]: [f32; 4]| [red, green, blue];
        warnings.composite(
            inspect(
                prepared.domain,
                prepared.contributor,
                rgb(source),
                rgb(input),
                clip.pre_mapping,
            ),
            alpha,
            clip.blend_mode == BlendMode::Normal,
        );
    })
}

fn pixel_with_input(
    prepared: &Prepared<'_>,
    shading: &Shading<'_>,
    x: usize,
    y: usize,
    observe: impl FnOnce([f32; 4], [f32; 4], f32),
) -> [f32; 4] {
    let clip = prepared.layer.clip;
    let point = output_point(x, y, shading.output);
    let Some(uv) = output_to_source(point, &prepared.transform, prepared.canvas) else {
        return [0.0; 4];
    };
    let source = sample(prepared.layer.source, uv);
    let texel = input_texel(prepared, source);
    let keyed = clip
        .chroma_key
        .as_ref()
        .map_or(texel, |key| key_pixel(texel, key));
    let covered = clip.mask.as_ref().map_or(1.0, |mask| {
        coverage(mask, uv[0], uv[1], prepared.canvas.input_aspect)
    });
    let (code, residual) = creative_color(prepared, shading, (x, y), keyed, covered);
    let color = match prepared.domain {
        Domain::Display => code,
        Domain::Mastered(_) => linear_from_creative(code, residual, prepared.graphics_white_scale),
    };
    let source_alpha = if prepared.is_adjustment() {
        1.0
    } else {
        keyed[3]
    };
    let alpha = source_alpha * prepared.transform.opacity * prepared.fade;
    let coordinate_x = (x as f32 + 0.5) / shading.output.width as f32;
    let (color, alpha) = prepared
        .transitions()
        .into_iter()
        .flatten()
        .fold((color, alpha), |(color, alpha), transition| {
            transition.apply(color, alpha, coordinate_x)
        });
    observe(source, texel, alpha);
    [color[0], color[1], color[2], alpha]
}

fn creative_color(
    prepared: &Prepared<'_>,
    shading: &Shading<'_>,
    (x, y): (usize, usize),
    keyed: [f32; 4],
    covered: f32,
) -> ([f32; 3], [f64; 3]) {
    let (ungraded, residual) = creative_input(prepared, keyed);
    let graded = grade_stage(ungraded, prepared);
    let mut color = mix(ungraded, graded, covered);
    if let Some(plan) = &prepared.grain {
        let fragment = fragment_coord(x, y, shading.output.height);
        color = apply_grain(color, fragment, plan, shading.grain_layers, shading.grain);
    }
    (color, residual)
}

fn creative_input(prepared: &Prepared<'_>, keyed: [f32; 4]) -> ([f32; 3], [f64; 3]) {
    let rgb = [keyed[0], keyed[1], keyed[2]];
    match (prepared.domain, prepared.contributor) {
        (Domain::Mastered(master), Contributor::Pq | Contributor::Hlg) => {
            let composite = to_composite(
                prepared.contributor,
                master,
                rgb,
                prepared.layer.clip.pre_mapping,
            );
            creative_from_linear709(creative_linear(prepared, composite))
        }
        (Domain::Mastered(_), Contributor::Composite) => {
            creative_from_linear709(creative_linear(prepared, rgb.map(f64::from)))
        }
        (_, Contributor::DisplayP3) => creative_from_linear709(p3_to_rec709(rgb)),
        (_, Contributor::Srgb) => creative_from_linear709(rgb.map(|v| srgb_eotf(f64::from(v)))),
        _ => (clamp_unit(rgb), [0.0; 3]),
    }
}

fn creative_linear(prepared: &Prepared<'_>, composite: Rgb) -> Rgb {
    let scale = prepared.graphics_white_scale;
    apply(rec2020_to_rec709(), composite).map(|channel| channel / scale)
}

fn p3_to_rec709(rgb: [f32; 3]) -> Rgb {
    apply(
        display_p3_to_rec709(),
        rgb.map(|value| srgb_eotf(f64::from(value))),
    )
}

fn creative_from_linear709(linear: Rgb) -> ([f32; 3], [f64; 3]) {
    let display = linear.map(|channel| channel.clamp(0.0, 1.0));
    let residual = std::array::from_fn(|channel| linear[channel] - display[channel]);
    (display.map(|channel| oetf(channel) as f32), residual)
}

fn linear_from_creative(code: [f32; 3], residual: [f64; 3], scale: f64) -> [f32; 3] {
    let linear =
        std::array::from_fn(|channel| (eotf(f64::from(code[channel])) + residual[channel]) * scale);
    apply(rec709_to_rec2020(), linear).map(|channel| channel as f32)
}

fn input_texel(prepared: &Prepared<'_>, texel: [f32; 4]) -> [f32; 4] {
    match (prepared.input, prepared.layer.lut) {
        (InputStage::BuiltIn, _) => to_rec709(prepared.profile, texel),
        (InputStage::ConversionLut, Some(lut)) => convert_with_lut(texel, lut, prepared),
        _ => texel,
    }
}

fn convert_with_lut(
    [red, green, blue, alpha]: [f32; 4],
    lut: &Lut3d,
    prepared: &Prepared<'_>,
) -> [f32; 4] {
    let [red, green, blue] = convert_in_space(
        [red, green, blue],
        lut,
        prepared.source_contributor,
        prepared.layer.clip.lut_colour_space,
        prepared.look_white_nits,
    );
    [red, green, blue, alpha]
}

fn grade_stage(rgb: [f32; 3], prepared: &Prepared<'_>) -> [f32; 3] {
    let graded = grade_with_curve(rgb, &prepared.layer.clip.color, prepared.curve.as_ref());
    match prepared.layer.lut {
        Some(lut) if prepared.look > 0.0 => {
            let look = look_in_space(
                graded,
                lut,
                prepared.layer.clip.lut_colour_space,
                prepared.look_white_nits,
            );
            mix(graded, look, prepared.look)
        }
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
