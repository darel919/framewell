use super::assets::{Assets, Image};
use super::colour;
use crate::color::input::shader_transform;
use crate::color::master::Contributor;
use crate::compositor::motion::sampled_transform;
use crate::compositor::{Output, fade_gain, progress_at};
use crate::model::{Clip, Transform, Transition, Us};
use crate::render::gles::shaders::Shader;
use crate::render::grain::frame_layers;
use crate::render::plan::colour::sdr_rendition_grade;
use crate::render::plan::{grain::grain_plan, kind_mode, mask::mask_plan};
use std::ffi::CStr;

pub struct Params<'a> {
    pub clip: &'a Clip,
    pub output: Output,
    pub source: (usize, usize),
    pub adjustment: bool,
    pub native_rgba: bool,
    pub contributor: Contributor,
    pub transform: Transform,
}

impl Params<'_> {
    pub fn set(
        &self,
        p: &impl Uniforms,
        shader: Shader,
        assets: &mut Assets<impl Image>,
    ) -> Result<(), String> {
        let clip = self.clip;
        let time = self.output.time_us;
        let local = time - clip.start_us;
        p.pair(
            c"resolution",
            [self.output.width as f32, self.output.height as f32],
        );
        match shader {
            Shader::Geometry | Shader::Fit => self.geometry(p),
            Shader::AppleLog2 => self.apple_log(p)?,
            Shader::Key => self.key(p)?,
            Shader::CreativeInput | Shader::Linearize => {
                colour::input(
                    p,
                    self.hdr_master_operand(),
                    self.contributor,
                    clip.pre_mapping,
                );
                self.graphics_white(p);
            }
            Shader::Grade => self.grade(p),
            Shader::Curve => assets.curve(clip)?,
            Shader::Conversion => {
                assets.lut(p, clip)?;
                let white = self.output.look_white_nits(self.contributor);
                colour::conversion(p, clip.lut_colour_space, self.contributor, white);
                self.graphics_white(p);
            }
            Shader::Look => {
                assets.lut(p, clip)?;
                let white = self.output.look_white_nits(self.contributor);
                colour::look(p, clip.lut_colour_space, white);
            }
            Shader::Mask => self.mask(p)?,
            Shader::Grain => self.grain(p, assets)?,
            Shader::Opacity => p.scalar(c"gain", sampled_transform(clip, local).opacity),
            Shader::Fade => p.scalar(c"gain", fade_gain(clip, time)),
            Shader::Transition => {
                p.pair(c"incoming", edge(clip.transition_in.as_ref(), local));
                p.pair(
                    c"outgoing",
                    edge(clip.transition_out.as_ref(), clip.end_us() - time),
                );
            }
            Shader::Composite => {
                p.integer(c"adjustment", self.adjustment as i32);
                p.integer(c"mode", super::super::shaders::blend_index(clip.blend_mode));
                p.scalar(c"blendWhite", self.output.blend_white() as f32);
            }
            Shader::Present | Shader::PresentHdr => {}
        }
        Ok(())
    }

    fn hdr_master_operand(&self) -> bool {
        colour::hdr_master(self.output.domain)
            && !sdr_rendition_grade(self.clip, self.contributor, self.output.domain)
    }

    fn graphics_white(&self, p: &impl Uniforms) {
        let scale = self.output.graphics_white_scale(self.contributor);
        p.scalar(c"graphicsWhiteScale", scale as f32);
    }

    fn geometry(&self, p: &impl Uniforms) {
        let t = &self.transform;
        let input = self.source.0 as f32 / self.source.1 as f32;
        let output = self.output.width as f32 / self.output.height as f32;
        let (sin, cos) = t.rotation.to_radians().sin_cos();
        p.pair(
            c"extent",
            [(input / output).min(1.0), (output / input).min(1.0)],
        );
        p.pair(c"offset", [t.x, t.y]);
        p.pair(c"rotation", [cos, sin]);
        p.scalar(c"scale", t.scale.max(0.0001));
        p.quad(
            c"crop",
            [
                t.crop_left,
                t.crop_bottom,
                1.0 - t.crop_right,
                1.0 - t.crop_top,
            ],
        );
        p.pair(c"sourceSize", [self.source.0 as f32, self.source.1 as f32]);
        p.integer(c"adjustment", self.adjustment as i32);
        p.integer(c"nativeRgba", self.native_rgba as i32);
    }

    fn key(&self, p: &impl Uniforms) -> Result<(), String> {
        let key = self
            .clip
            .chroma_key
            .as_ref()
            .ok_or("renderer.missing: Missing chroma key")?;
        p.triple(c"keyColor", key.color);
        p.triple(c"keyParams", [key.similarity, key.smoothness, key.spill]);
        Ok(())
    }

    fn mask(&self, p: &impl Uniforms) -> Result<(), String> {
        self.geometry(p);
        let mask = mask_plan(
            self.clip
                .mask
                .as_ref()
                .ok_or("renderer.missing: Missing mask")?,
        );
        let (sin, cos) = mask.rotation.sin_cos();
        p.scalar(c"aspect", self.source.0 as f32 / self.source.1 as f32);
        p.pair(c"center", mask.center);
        p.pair(c"maskSize", mask.size);
        p.pair(c"turn", [cos, sin]);
        p.scalar(c"feather", mask.feather);
        p.integer(c"ellipse", mask.ellipse as i32);
        p.integer(c"inverted", mask.invert as i32);
        Ok(())
    }

    fn grade(&self, p: &impl Uniforms) {
        let grade = &self.clip.color;
        let auto = grade.auto.unwrap_or_default();
        let (sin, cos) = grade.hue_degrees.to_radians().sin_cos();
        p.triple(c"autoLift", auto.lift);
        p.triple(c"autoGamma", auto.gamma);
        p.triple(c"autoGain", auto.gain);
        p.triple(c"lift", grade.lift);
        p.triple(c"gammaValue", grade.gamma);
        p.triple(c"gain", grade.gain);
        p.scalar(c"saturation", grade.saturation);
        p.scalar(c"lightness", grade.lightness);
        p.pair(c"hue", [cos, sin]);
    }

    fn apple_log(&self, p: &impl Uniforms) -> Result<(), String> {
        let t = shader_transform(self.clip.source_profile)
            .ok_or("renderer.missing: Missing input transform")?;
        p.quad(
            c"transfer",
            [t.r0, t.sigma, t.beta, t.gamma].map(|x| x as f32),
        );
        p.triple(
            c"thresholds",
            [t.delta, t.code_threshold, t.shoulder_start].map(|x| x as f32),
        );
        p.triple(c"row0", t.rows[0].map(|x| x as f32));
        p.triple(c"row1", t.rows[1].map(|x| x as f32));
        p.triple(c"row2", t.rows[2].map(|x| x as f32));
        Ok(())
    }

    fn grain(&self, p: &impl Uniforms, assets: &mut Assets<impl Image>) -> Result<(), String> {
        let plan = grain_plan(self.clip.film_grain.as_ref(), self.output.height as Us)
            .ok_or("renderer.missing: Missing grain plan")?;
        p.triple(
            c"params",
            [plan.strength, plan.pixels_per_texel, plan.chroma],
        );
        p.offsets(frame_layers(self.output.time_us));
        assets.grain()
    }
}

fn edge(transition: Option<&Transition>, time: Us) -> [f32; 2] {
    transition.map_or([0.0, 1.0], |edge| {
        [
            kind_mode(edge.kind),
            progress_at(Some(edge.duration_us), time),
        ]
    })
}

pub trait Uniforms {
    fn integer(&self, name: &CStr, value: i32);
    fn scalar(&self, name: &CStr, value: f32);
    fn pair(&self, name: &CStr, value: [f32; 2]);
    fn triple(&self, name: &CStr, value: [f32; 3]);
    fn quad(&self, name: &CStr, value: [f32; 4]);
    fn offsets(&self, values: [f32; 9]);
}
