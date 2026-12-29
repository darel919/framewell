pub(crate) mod assets;
pub(crate) mod colour;
pub(crate) mod composition;
mod egl;
mod egl_fence;
pub(crate) mod external_window;
mod gl;
pub(crate) mod monitor;
mod program;
pub(crate) mod shared;
mod shared_import;
mod texture;
mod timer;
pub(crate) mod uniforms;

use super::FramePlan;
use super::shaders::Shader;
use crate::monitor::HdrTransfer;
use crate::render::fault::{self, Intent, Session};
use crate::render::gpu_timing;
use crate::trace;
use assets::{Assets, Image};
use composition::{Backend, Pictures, Stack};
use egl::Window;
use jni::JNIEnv;
use jni::objects::JObject;
use program::Programs;
use texture::{Targets, Texture};
use timer::Timer;
use uniforms::Params;

pub struct Renderer {
    programs: Programs,
    targets: Targets,
    assets: Assets<Texture>,
    hdr_capture: monitor::Capture,
    timer: Timer,
    sharing: Option<shared::Producer>,
    window: Window,
    exporting: bool,
    hdr: Option<HdrTransfer>,
    hdr_presented: bool,
}

impl Renderer {
    pub fn open(env: &JNIEnv, surface: &JObject, hdr: Option<HdrTransfer>) -> Result<Self, String> {
        if let Some(transfer) = hdr {
            match monitor::open_hdr_window(env, surface, transfer) {
                Ok(window) => {
                    let mut renderer = Self::with_window(window, false)?;
                    renderer.hdr = Some(transfer);
                    return Ok(renderer);
                }
                Err(reason) => trace::hdr_window_fallback(&reason),
            }
        }
        Self::with_window(Window::open(env, surface)?, false)
    }

    pub fn hdr_presented(&self) -> bool {
        self.hdr_presented
    }

    pub fn external_preview() -> Result<Self, String> {
        Self::with_window(Window::offscreen((1, 1))?, false)
    }

    pub fn offscreen(size: (usize, usize)) -> Result<Self, String> {
        Self::with_window(Window::offscreen(size)?, true)
    }

    pub(crate) fn scope_preview(size: (usize, usize)) -> Result<Self, String> {
        Self::with_window(Window::offscreen(size)?, false)
    }

    pub fn probe(size: (usize, usize), lut: &crate::render::Lut3d) -> Result<Self, String> {
        let mut renderer = Self::with_window(Window::offscreen(size)?, true)?;
        for shader in super::shaders::ALL {
            renderer.programs.bind(shader)?;
        }
        renderer.assets.preload(lut)?;
        Ok(renderer)
    }

    pub fn argb(&mut self, plan: &FramePlan, pixels: &[i32]) -> Result<Vec<i32>, String> {
        let mut session = Session::new(Intent::Diagnostic);
        self.render(plan, Pictures::Argb(pixels), &mut session)?;
        read_argb(plan, "read probe pixels")
    }

    pub fn preload(&mut self, lut: &crate::render::Lut3d) -> Result<(), String> {
        self.assets.preload(lut)
    }

    pub fn encoder(window: *mut std::ffi::c_void) -> Result<Self, String> {
        Self::with_window(Window::acquire(window.cast(), true)?, true)
    }

    fn with_window(window: Window, exporting: bool) -> Result<Self, String> {
        Ok(Self {
            programs: Programs::default(),
            targets: Targets::new()?,
            assets: Assets::default(),
            hdr_capture: monitor::Capture::default(),
            timer: Timer::default(),
            sharing: None,
            window,
            exporting,
            hdr: None,
            hdr_presented: false,
        })
    }

    pub(crate) fn encode(
        &mut self,
        plan: &FramePlan,
        pixels: Pictures<'_>,
        pts: i64,
        session: &mut Session,
    ) -> Result<(), String> {
        self.window.timestamp(pts)?;
        self.draw(plan, pixels, session)?;
        Ok(())
    }

    pub(crate) fn draw(
        &mut self,
        plan: &FramePlan,
        pixels: Pictures<'_>,
        session: &mut Session,
    ) -> Result<bool, String> {
        self.render(plan, pixels, session).and_then(|fault| {
            self.present_window()?;
            Ok(fault)
        })
    }

    pub(crate) fn draw_program(
        &mut self,
        plan: &FramePlan,
        pixels: Pictures<'_>,
        local: bool,
        session: &mut Session,
    ) -> Result<(bool, Option<u64>, u64), String> {
        self.publish_timing();
        self.timer.begin();
        let composition = self.compose_targets(plan, pixels, session);
        self.timer.end();
        let (index, fault) = composition?;
        let mut local_us = 0;
        if local {
            self.draw_window(plan, index, session.intent())?;
            self.present_window()?;
            local_us = monitor::monotonic_us();
        }
        let frame = if fault {
            None
        } else {
            self.share_program(plan, index).unwrap_or_else(|reason| {
                trace::present_fallback(&reason);
                None
            })
        };
        unsafe { gl::glBindFramebuffer(gl::FRAMEBUFFER, 0) };
        Ok((fault, frame, local_us))
    }

    pub(crate) fn scope_composite(
        &mut self,
        plan: &FramePlan,
        pixels: Pictures<'_>,
        session: &mut Session,
    ) -> Result<(Vec<[f32; 4]>, bool), String> {
        let (index, fault) = self.compose_targets(plan, pixels, session)?;
        let frame = self.targets.composite(index)?;
        unsafe { gl::glBindFramebuffer(gl::FRAMEBUFFER, 0) };
        Ok((frame, fault))
    }

    fn share_program(&mut self, plan: &FramePlan, index: usize) -> Result<Option<u64>, String> {
        if self.sharing.is_none() {
            self.sharing = Some(shared::Producer::new(&self.window)?);
        }
        let share = self
            .sharing
            .as_mut()
            .ok_or("renderer.unavailable: Program sharing is unavailable")?;
        let size = (plan.output.width, plan.output.height);
        share
            .publish(&self.targets, index, size, plan.output.domain)
            .map(|token| Some(token.unwrap_or(0)))
    }

    fn render(
        &mut self,
        plan: &FramePlan,
        pixels: Pictures<'_>,
        session: &mut Session,
    ) -> Result<bool, String> {
        self.publish_timing();
        self.timer.begin();
        let drawn = self.draw_targets(plan, pixels, session);
        self.timer.end();
        drawn
    }

    fn draw_targets(
        &mut self,
        plan: &FramePlan,
        pixels: Pictures<'_>,
        session: &mut Session,
    ) -> Result<bool, String> {
        let (index, fault) = self.compose_targets(plan, pixels, session)?;
        self.draw_window(plan, index, session.intent())?;
        Ok(fault)
    }

    fn compose_targets(
        &mut self,
        plan: &FramePlan,
        pixels: Pictures<'_>,
        session: &mut Session,
    ) -> Result<(usize, bool), String> {
        self.targets
            .begin((plan.output.width, plan.output.height))?;
        self.compose(plan, pixels, session)
    }

    fn draw_window(
        &mut self,
        plan: &FramePlan,
        index: usize,
        intent: Intent,
    ) -> Result<(), String> {
        self.targets.window(index, self.window.size()?);
        match self.hdr {
            Some(transfer) => self.hdr_capture.present(plan.output.domain, transfer),
            None => self.present(plan, intent),
        }
    }

    fn present_window(&mut self) -> Result<(), String> {
        self.window.present()?;
        if let Some(transfer) = self.hdr {
            self.window.confirm_hdr(transfer)?;
            self.hdr_presented = true;
        }
        Ok(())
    }

    fn present(&mut self, plan: &FramePlan, intent: Intent) -> Result<(), String> {
        let program = self.programs.bind(Shader::Present)?;
        colour::present(program, plan.output.domain, intent);
        program.draw()
    }

    fn publish_timing(&mut self) {
        if let Some(sample) = self.timer.collect() {
            gpu_timing::publish(sample);
        }
    }
}

fn read_words(plan: &FramePlan, action: &str) -> Result<Vec<i32>, String> {
    let (w, h) = (plan.output.width, plan.output.height);
    let size = w
        .checked_mul(h)
        .ok_or("renderer.invalid: Invalid readback dimensions")?;
    let mut data = Vec::<i32>::new();
    data.try_reserve_exact(size)
        .map_err(|error| error.to_string())?;
    data.resize(size, 0);
    unsafe {
        gl::glReadPixels(
            0,
            0,
            w as i32,
            h as i32,
            gl::RGBA,
            gl::UNSIGNED_BYTE,
            data.as_mut_ptr().cast(),
        );
    }
    gl::check(action)?;
    Ok(data)
}

fn read_argb(plan: &FramePlan, action: &str) -> Result<Vec<i32>, String> {
    let data = read_words(plan, action)?;
    Ok(data
        .chunks_exact(plan.output.width)
        .rev()
        .flatten()
        .map(|pixel| {
            let [r, g, b, a] = pixel.to_le_bytes();
            i32::from_le_bytes([b, g, r, a])
        })
        .collect())
}

impl Backend for Renderer {
    type Texture = Texture;

    fn backend(&self) -> fault::Backend {
        fault::Backend::OpenGlEs
    }

    fn exporting(&self) -> bool {
        self.exporting
    }

    fn recover(&self) {
        let _ = gl::check("recover effect");
    }

    fn pass(
        &mut self,
        shader: Shader,
        params: &Params,
        source: Option<&Texture>,
        stack: &Stack,
    ) -> Result<usize, String> {
        let next = self.targets.target(&stack.protected())?;
        self.targets.inputs(stack.current, stack.reference(shader));
        match source {
            Some(source) => source.bind(2),
            None => Texture::unbind_asset(),
        }
        let program = self.programs.bind(shader)?;
        params.set(program, shader, &mut self.assets)?;
        program.draw()?;
        Ok(next)
    }
}
