use super::super::shaders::Shader;
use super::super::{FramePlan, Input, Layer, Pass, passes};
use super::assets::Image;
use super::uniforms::Params;
use crate::compositor::Output;
use crate::compositor::motion::sampled_transform;
use crate::model::Transform;
use crate::playback::effect_health::{Outcome, isolate};
use crate::reference::generator;
use crate::trace;

pub(crate) struct Stack {
    pub backdrop: usize,
    pub current: usize,
    pub ungraded: usize,
    fault: bool,
}

pub(crate) trait Backend {
    type Texture: Image;

    fn exporting(&self) -> bool;
    fn recover(&self) {}
    fn pass(
        &mut self,
        shader: Shader,
        params: &Params,
        source: Option<&Self::Texture>,
        stack: &Stack,
    ) -> Result<usize, String>;

    fn compose(&mut self, plan: &FramePlan, mut pixels: &[i32]) -> Result<(usize, bool), String> {
        let output = plan.output;
        let mut stack = Stack {
            backdrop: 0,
            current: 0,
            ungraded: 0,
            fault: false,
        };
        for layer in &plan.layers {
            let (params, texture) = upload::<Self::Texture>(layer, output, &mut pixels)?;
            self.layer(params, texture.as_ref(), &mut stack, plan.effects)?;
        }
        if !pixels.is_empty() {
            return Err("Unexpected extra source pixels".into());
        }
        Ok((stack.backdrop, stack.fault))
    }

    fn layer(
        &mut self,
        mut params: Params,
        texture: Option<&Self::Texture>,
        stack: &mut Stack,
        effects: bool,
    ) -> Result<(), String> {
        let stages = passes(params.clip, effects);
        stack.current = stack.backdrop;
        stack.ungraded = stack.backdrop;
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
        let (before_grade, from_grade): (Vec<Pass>, Vec<Pass>) = stages
            .into_iter()
            .filter(|pass| pass.shader != Shader::Geometry)
            .partition(|pass| pass.shader < Shader::Grade);
        for pass in before_grade {
            self.effect(pass, &mut params, None, stack)?;
        }
        stack.ungraded = stack.current;
        for pass in from_grade {
            self.effect(pass, &mut params, None, stack)?;
        }
        stack.backdrop = self.pass(Shader::Composite, &params, None, stack)?;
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
    pixels: &mut &[i32],
) -> Result<(Params<'a>, Option<T>), String> {
    let size = (output.width, output.height);
    let (source, texture) = match &layer.input {
        Input::Backdrop => (size, None),
        Input::Text { pixels, .. } => (size, Some(T::source(size, pixels)?)),
        Input::Picture(need) => {
            let count = need
                .width
                .checked_mul(need.height)
                .ok_or("Frame too large")?;
            let (data, rest) = pixels
                .split_at_checked(count)
                .ok_or("Missing source pixels")?;
            *pixels = rest;
            let size = (need.width, need.height);
            (size, Some(T::source(size, data)?))
        }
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
        transform: Transform::default(),
    };
    Ok((params, texture))
}
