pub(crate) mod assets;
pub(crate) mod composition;
mod egl;
mod gl;
mod program;
mod texture;
mod timer;
pub(crate) mod uniforms;

use super::FramePlan;
use super::shaders::Shader;
use crate::render::gpu_timing;
use assets::{Assets, Image};
use composition::{Backend, Stack};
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
    timer: Timer,
    window: Window,
    exporting: bool,
}

impl Renderer {
    pub fn open(env: &JNIEnv, surface: &JObject) -> Result<Self, String> {
        Self::with_window(Window::open(env, surface)?, false)
    }

    pub fn offscreen(size: (usize, usize)) -> Result<Self, String> {
        Self::with_window(Window::offscreen(size)?, true)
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
        self.render(plan, pixels)?;
        let (w, h) = (plan.output.width, plan.output.height);
        let mut data = vec![0u32; w * h];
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
        gl::check("read probe pixels")?;
        Ok(data
            .chunks_exact(w)
            .rev()
            .flatten()
            .map(|pixel| {
                let [r, g, b, a] = pixel.to_le_bytes();
                i32::from_le_bytes([b, g, r, a])
            })
            .collect())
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
            timer: Timer::default(),
            window,
            exporting,
        })
    }

    pub fn encode(&mut self, plan: &FramePlan, pixels: &[i32], pts: i64) -> Result<(), String> {
        self.window.timestamp(pts)?;
        if self.draw(plan, pixels)? {
            return Err("Could not draw an export effect".into());
        }
        Ok(())
    }

    pub fn draw(&mut self, plan: &FramePlan, pixels: &[i32]) -> Result<bool, String> {
        self.render(plan, pixels).and_then(|fault| {
            self.window.present()?;
            Ok(fault)
        })
    }

    fn render(&mut self, plan: &FramePlan, pixels: &[i32]) -> Result<bool, String> {
        self.publish_timing();
        self.timer.begin();
        let drawn = self.draw_targets(plan, pixels);
        self.timer.end();
        drawn
    }

    fn draw_targets(&mut self, plan: &FramePlan, pixels: &[i32]) -> Result<bool, String> {
        self.targets
            .begin((plan.output.width, plan.output.height))?;
        let (index, fault) = self.compose(plan, pixels)?;
        self.targets.window(index, self.window.size()?);
        self.programs.bind(Shader::Present)?.draw()?;
        Ok(fault)
    }

    fn publish_timing(&mut self) {
        if let Some(sample) = self.timer.collect() {
            gpu_timing::publish(sample);
        }
    }
}

impl Backend for Renderer {
    type Texture = Texture;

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
        let next = self
            .targets
            .target(&[stack.backdrop, stack.current, stack.ungraded])?;
        let reference = if shader == Shader::Composite {
            stack.backdrop
        } else {
            stack.ungraded
        };
        self.targets.inputs(stack.current, reference);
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
