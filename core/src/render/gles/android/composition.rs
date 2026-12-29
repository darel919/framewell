use super::super::shaders::Shader;
use super::super::{FramePlan, Input, Layer, Pass, intended_stages, passes};
use super::assets::Image;
use super::colour::hdr_master;
use super::uniforms::Params;
use crate::color::master::Contributor;
use crate::color::source::resolve;
use crate::compositor::motion::sampled_transform;
use crate::compositor::{Domain, Frame as Picture, Gamut, Output};
use crate::model::{SourceProfile, Transform};
use crate::playback::effect_health::{Outcome, isolate};
use crate::reference::generator;
use crate::render::fault::{self, Frame, Session, Span};
use crate::trace;

#[derive(Default)]
pub(crate) struct Stack {
    pub backdrop: usize,
    pub current: usize,
    pub ungraded: usize,
    encoded: usize,
    completed: Vec<&'static str>,
    fault: bool,
}

impl Stack {
    pub fn outcome(&self) -> (usize, bool) {
        (self.backdrop, self.fault)
    }

    pub fn protected(&self) -> [usize; 4] {
        [self.backdrop, self.current, self.ungraded, self.encoded]
    }

    pub fn reference(&self, shader: Shader) -> usize {
        match shader {
            Shader::Composite => self.backdrop,
            Shader::Linearize => self.encoded,
            _ => self.ungraded,
        }
    }
}

pub(crate) enum Pictures<'a> {
    Argb(&'a [i32]),
    Decoded(&'a [Picture]),
}

impl Pictures<'_> {
    fn is_empty(&self) -> bool {
        match self {
            Self::Argb(values) => values.is_empty(),
            Self::Decoded(values) => values.is_empty(),
        }
    }
}

pub(crate) trait Backend {
    type Texture: Image;

    fn backend(&self) -> fault::Backend;
    fn exporting(&self) -> bool;
    fn recover(&self) {}
    fn pass(
        &mut self,
        shader: Shader,
        params: &Params,
        source: Option<&Self::Texture>,
        stack: &Stack,
    ) -> Result<usize, String>;

    fn compose(
        &mut self,
        plan: &FramePlan,
        mut pixels: Pictures<'_>,
        session: &mut Session,
    ) -> Result<(usize, bool), String> {
        let output = plan.output;
        if session.intent() == fault::Intent::Export {
            for clip in &plan.required {
                if !plan
                    .layers
                    .iter()
                    .any(|layer| std::ptr::eq(layer.clip, *clip))
                {
                    fault::missing_layer(session, self.backend(), clip, output.time_us);
                }
            }
        }
        let mut stack = Stack::default();
        for layer in &plan.layers {
            let (params, texture) = upload::<Self::Texture>(layer, output, &mut pixels)?;
            self.layer(params, texture.as_ref(), &mut stack, plan.effects, session)?;
        }
        if !pixels.is_empty() {
            return Err("renderer.failed: Unexpected extra source pixels".into());
        }
        Ok(stack.outcome())
    }

    fn layer(
        &mut self,
        mut params: Params,
        texture: Option<&Self::Texture>,
        stack: &mut Stack,
        effects: bool,
        session: &mut Session,
    ) -> Result<(), String> {
        let stages = passes(params.clip, effects);
        let scheduled: Vec<&'static str> = stages.iter().map(|pass| pass.id).collect();
        stack.completed.clear();
        stack.current = stack.backdrop;
        stack.ungraded = stack.backdrop;
        stack.encoded = stack.backdrop;
        let mut transformed = false;
        if let Some(pass) = stages
            .first()
            .filter(|pass| pass.shader == Shader::Geometry)
        {
            transformed = self.effect(*pass, &mut params, texture, stack)?;
        }
        if !transformed {
            params.transform = Transform::default();
            stack.current = self.pass(Shader::Fit, &params, texture, stack)?;
        }
        self.grade_and_composite(stages, &mut params, stack)?;
        observe_layer(
            session,
            self.backend(),
            &params,
            effects,
            &scheduled,
            &stack.completed,
        );
        Ok(())
    }

    fn grade_and_composite(
        &mut self,
        stages: Vec<Pass>,
        params: &mut Params,
        stack: &mut Stack,
    ) -> Result<(), String> {
        let grade = stages.partition_point(|pass| pass.shader < Shader::Grade);
        let transition = stages.partition_point(|pass| pass.shader < Shader::Transition);
        let needs_creative_input = params.contributor == Contributor::DisplayP3;
        for &pass in &stages[..grade] {
            if pass.shader == Shader::Geometry {
                continue;
            }
            let applied = self.effect(pass, params, None, stack)?;
            if applied
                && pass.shader == Shader::Conversion
                && params.contributor == Contributor::DisplayP3
            {
                params.contributor = Contributor::of_lut_space(params.clip.lut_colour_space);
            }
        }
        let mastered = matches!(params.output.domain, Domain::Mastered(_));
        if mastered {
            stack.encoded = stack.current;
        }
        if mastered || needs_creative_input {
            stack.current = self.pass(Shader::CreativeInput, params, None, stack)?;
        }
        stack.ungraded = stack.current;
        for &pass in &stages[grade..transition] {
            self.effect(pass, params, None, stack)?;
        }
        if mastered {
            stack.current = self.pass(Shader::Linearize, params, None, stack)?;
            stack.encoded = stack.backdrop;
        }
        for &pass in &stages[transition..] {
            self.effect(pass, params, None, stack)?;
        }
        stack.backdrop = self.pass(Shader::Composite, params, None, stack)?;
        Ok(())
    }

    fn effect(
        &mut self,
        pass: Pass,
        params: &mut Params,
        texture: Option<&Self::Texture>,
        stack: &mut Stack,
    ) -> Result<bool, String> {
        let clip = params.clip;
        let exporting = self.exporting();
        let mut draw = || {
            trace::gpu_pass(pass.id, pass.shader);
            if pass.shader == Shader::Geometry {
                params.transform = sampled_transform(clip, params.output.time_us - clip.start_us);
            }
            self.pass(pass.shader, params, texture, stack)
        };
        let outcome = if exporting {
            Outcome::Applied(draw()?)
        } else {
            isolate(clip, pass.id, draw)
        };
        Ok(match outcome {
            Outcome::Applied(next) => {
                stack.current = next;
                stack.completed.push(pass.id);
                true
            }
            Outcome::Disabled => false,
            Outcome::Failed => {
                stack.fault = true;
                self.recover();
                false
            }
        })
    }
}

fn upload<'a, T: Image>(
    layer: &'a Layer,
    output: Output,
    pixels: &mut Pictures<'_>,
) -> Result<(Params<'a>, Option<T>), String> {
    let size = (output.width, output.height);
    let hdr = hdr_master(output.domain);
    let still = matches!(&layer.input, Input::Picture(need) if need.still);
    let mut contributor = if hdr && (still || matches!(&layer.input, Input::Text { .. })) {
        Contributor::Srgb
    } else {
        Contributor::Sdr
    };
    let mut native_rgba = false;
    let (source, texture) = match &layer.input {
        Input::Backdrop => (size, None),
        Input::Text { pixels, .. } => (size, Some(T::source(size, pixels)?)),
        Input::Picture(need) => match pixels {
            Pictures::Argb(pixels) => {
                if matches!(output.domain, Domain::Mastered(_)) && need.hdr.is_some() {
                    return Err(
                        "renderer.hdr: Mastered HDR requires decoded P010 pixels; this route supplied RGBA8"
                            .into(),
                    );
                }
                let count = need
                    .width
                    .checked_mul(need.height)
                    .ok_or("renderer.limit: Frame too large")?;
                let (data, rest) = pixels
                    .split_at_checked(count)
                    .ok_or("renderer.missing: Missing source pixels")?;
                *pixels = rest;
                let size = (need.width, need.height);
                (size, Some(T::source(size, data)?))
            }
            Pictures::Decoded(pictures) => {
                let (frame, rest) = pictures
                    .split_first()
                    .ok_or("renderer.missing: Missing decoded source picture")?;
                *pictures = rest;
                native_rgba = true;
                contributor = frame_contributor(layer, frame, still, hdr);
                if matches!(output.domain, Domain::Mastered(_))
                    && contributor.is_hdr()
                    && need.hdr.is_none()
                {
                    return Err("renderer.hdr: The HDR input interpretation requires confirmed high-precision video decoding".into());
                }
                ((frame.width(), frame.height()), Some(T::decoded(frame)?))
            }
        },
        Input::Generator(pattern) => {
            let data = generator::image(pattern, size.0 as i32, size.1 as i32);
            let pixels: Vec<_> = data.into_iter().map(|pixel| pixel as i32).collect();
            (size, Some(T::source(size, &pixels)?))
        }
    };
    let params = Params {
        clip: layer.clip,
        output,
        source,
        adjustment: texture.is_none(),
        native_rgba,
        contributor: if texture.is_none() {
            Contributor::Composite
        } else {
            contributor
        },
        transform: Transform::default(),
    };
    Ok((params, texture))
}

fn frame_contributor(layer: &Layer<'_>, frame: &Picture, still: bool, hdr: bool) -> Contributor {
    match frame.still_gamut() {
        Some(Gamut::DisplayP3) => Contributor::DisplayP3,
        _ if still && hdr => Contributor::Srgb,
        Some(Gamut::Rec709) => Contributor::Sdr,
        None => video_contributor(layer, frame.colour()),
    }
}

pub(crate) fn video_contributor(
    layer: &Layer<'_>,
    colour: Option<crate::model::ColourTags>,
) -> Contributor {
    match resolve(layer.clip.source_profile, colour) {
        SourceProfile::Pq => Contributor::Pq,
        SourceProfile::Hlg => Contributor::Hlg,
        _ => Contributor::Sdr,
    }
}

fn observe_layer(
    session: &mut Session,
    backend: fault::Backend,
    params: &Params,
    effects: bool,
    scheduled: &[&str],
    completed: &[&str],
) {
    let intended = intended_stages(params.clip);
    let at_us = params.output.time_us;
    let frame = Frame {
        clip_id: &params.clip.id,
        backend,
        span: Span {
            start_us: at_us,
            end_us: at_us.saturating_add(1),
        },
        user_disabled: !effects,
        intended: &intended,
        scheduled,
        completed,
    };
    let _ = session.observe(&frame);
}
