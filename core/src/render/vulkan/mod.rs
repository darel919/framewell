mod batch;
mod device;
mod external;
mod ffi;
mod memory;
mod pipelines;
mod presentation;
pub(crate) mod shared;
mod surface;
mod timer;
mod types;
mod upload;
mod window;

use super::fault::{self, Intent, Session};
use super::gles::FramePlan;
use super::gles::android::assets::{Assets, Image};
use super::gles::android::colour;
use super::gles::android::composition::{Backend, Pictures, Stack};
use super::gles::android::uniforms::{Params, Uniforms};
use super::gles::shaders::{ALL, Shader};
use super::gpu_timing;
use super::probe::checks::{Checks, Failed, Status};
use super::vulkan_features::{API_VERSION, FEATURES};
use crate::compositor::Domain;
use crate::monitor::HdrTransfer;
use batch::Batch;
use device::{Adapter, Device};
use memory::Buffer;
use pipelines::{Pipelines, Values};
use std::cell::RefCell;
use std::mem::ManuallyDrop;
use std::ops::{Deref, DerefMut};
use std::thread;
use std::time::{Duration, Instant};
use timer::Timer;
use upload::Pixels;
pub use window::Window;

pub fn fingerprint() -> Result<[u32; 4], String> {
    Adapter::discover().map(|adapter| adapter.identity)
}

const ZERO_COPY: &str = "zeroCopy";

fn record_zero_copy(checks: &mut Checks, result: Result<(), external::ZeroCopyError>) {
    let (status, reason) = match result {
        Ok(()) => (
            Status::Pass,
            "AHardwareBuffer import with an external YCbCr sampler works".to_string(),
        ),
        Err(external::ZeroCopyError::Absent(reason)) => (Status::Unsupported, reason.to_string()),
        Err(external::ZeroCopyError::Failed(reason)) => (Status::Fail, reason),
    };
    checks.record(
        ZERO_COPY,
        status,
        Some(format!(
            "{reason}; this allocation probe does not sample decoder output"
        )),
    );
}

fn frame_buffers(
    device: &Device,
    size: (usize, usize),
) -> Result<(Buffer, Buffer, Vec<Buffer>), String> {
    let count = size
        .0
        .checked_mul(size.1)
        .filter(|&n| n > 0 && n <= (1 << 23))
        .ok_or("renderer.limit: Vulkan frame exceeds core buffer limits")?;
    let output = Buffer::new(device, count as u64 * 4, 33, true)?;
    let hdr_output = Buffer::new(device, count as u64 * 4, 33, true)?;
    let targets: Vec<Buffer> = (0..4)
        .map(|_| Buffer::new(device, count as u64 * 16, 35, false))
        .collect::<Result<_, _>>()?;
    Ok((output, hdr_output, targets))
}

pub fn hdr_window_supported() -> bool {
    external::instance_advertises(external::SWAPCHAIN_COLOUR)
}

pub struct Renderer {
    state: ManuallyDrop<RendererState>,
}

pub struct RendererState {
    shared_submissions: shared::Submissions,
    batch: Batch,
    pipelines: Pipelines,
    targets: Vec<Buffer>,
    output: Buffer,
    hdr_output: Buffer,
    program_readback: Option<Buffer>,
    program_index: Option<usize>,
    assets: Assets<Pixels>,
    size: (usize, usize),
    strict: bool,
    timing: Timer,
    surface_sample: Option<surface::Sample>,
    surface_program: Option<surface::Program>,
    presentation: Option<presentation::Presentation>,
    device: Device,
}

thread_local! {
    static RETIRED_RENDERERS: RefCell<Vec<ManuallyDrop<RendererState>>> = const { RefCell::new(Vec::new()) };
}

impl RendererState {
    fn retire_presentations(&mut self) -> Result<(), String> {
        let Some(presentation) = self.presentation.take() else {
            return Ok(());
        };
        match presentation::Presentation::retire(presentation) {
            Ok(()) => Ok(()),
            Err((reason, Some(presentation))) => {
                self.presentation = Some(presentation);
                Err(reason)
            }
            Err((_, None)) => Ok(()),
        }
    }

    fn ready_to_drop(&mut self) -> bool {
        let batch_ready = match self.batch.poll_completion() {
            Ok(ready) => ready,
            Err(_) => !self.batch.completion_pending(),
        };
        batch_ready && self.shared_submissions.ready().unwrap_or(false)
    }
}

impl Deref for Renderer {
    type Target = RendererState;

    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl DerefMut for Renderer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        let deadline = Instant::now() + Duration::from_millis(20);
        loop {
            if self.state.ready_to_drop() && self.state.retire_presentations().is_ok() {
                unsafe { ManuallyDrop::drop(&mut self.state) };
                return;
            }
            if Instant::now() >= deadline {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        let mut state = ManuallyDrop::new(unsafe { ManuallyDrop::take(&mut self.state) });
        let retained = RETIRED_RENDERERS
            .try_with(|retired| {
                let Ok(mut retired) = retired.try_borrow_mut() else {
                    return false;
                };
                retired.push(ManuallyDrop::new(unsafe { ManuallyDrop::take(&mut state) }));
                true
            })
            .unwrap_or(false);
        if !retained {
            std::mem::forget(state);
        }
    }
}

fn reap_retired_renderers() {
    RETIRED_RENDERERS.with_borrow_mut(|retired| {
        let mut index = 0;
        while index < retired.len() {
            if retired[index].ready_to_drop() && retired[index].retire_presentations().is_ok() {
                let mut state = retired.swap_remove(index);
                unsafe { ManuallyDrop::drop(&mut state) };
            } else {
                index += 1;
            }
        }
    });
}

impl Renderer {
    pub fn open(size: (usize, usize), strict: bool) -> Result<Self, String> {
        Self::create(Device::open()?, size, strict)
    }

    pub fn probe(size: (usize, usize), checks: &mut Checks) -> Result<Self, Failed> {
        let device = checks.run("device", Device::open())?;
        record_zero_copy(checks, external::probe(&device.adapter));
        checks.run("pipelines", Self::create(device, size, true))
    }

    pub fn round_trip(&mut self, pixels: &[i32]) -> Result<Vec<i32>, String> {
        let source = Pixels::source(self.size, pixels)?;
        let bytes = self.size.0 as u64 * self.size.1 as u64 * 4;
        let mut readback = Buffer::new(&self.device, bytes, 2, true)?;
        self.batch
            .begin(&self.device, 1, &readback, &self.timing, 1)?;
        self.batch.read_back(&self.device, &source, &readback)?;
        if let Err(error) = self.batch.submit_and_wait(&self.device, 5_000_000_000) {
            if self.batch.completion_pending() {
                self.batch.retain_until_complete(readback);
            }
            return Err(error);
        }
        Ok(readback.words().iter().map(|&word| word as i32).collect())
    }

    fn create(device: Device, size: (usize, usize), strict: bool) -> Result<Self, String> {
        reap_retired_renderers();
        let pipelines = Pipelines::create(device.raw)?;
        let (output, hdr_output, targets) = frame_buffers(&device, size)?;
        let batch = Batch::new(&device)?;
        let timing = Timer::new(&device);
        Ok(Self {
            state: ManuallyDrop::new(RendererState {
                shared_submissions: shared::Submissions::new(),
                batch,
                pipelines,
                targets,
                output,
                hdr_output,
                program_readback: None,
                program_index: None,
                assets: Assets::default(),
                size,
                strict,
                timing,
                surface_sample: None,
                surface_program: None,
                presentation: None,
                device,
            }),
        })
    }

    pub fn resize(&mut self, size: (usize, usize)) -> Result<(), String> {
        self.batch.ensure_complete()?;
        let (output, hdr_output, targets) = frame_buffers(&self.device, size)?;
        self.shared_submissions.retire_targets(&mut self.targets)?;
        self.output = output;
        self.hdr_output = hdr_output;
        self.targets = targets;
        self.size = size;
        self.program_readback = None;
        self.program_index = None;
        Ok(())
    }

    pub fn preload(&mut self, lut: &crate::render::Lut3d) -> Result<(), String> {
        self.batch.ensure_complete()?;
        upload::check_lut(&self.device, lut)?;
        self.assets.preload(lut)
    }

    pub(crate) fn draw(
        &mut self,
        plan: &FramePlan,
        pixels: Pictures<'_>,
        session: &mut Session,
    ) -> Result<(&[u32], bool), String> {
        let faulted = self.dispatch(plan, Some(pixels), session, None)?;
        self.batch.complete(5_000_000_000)?;
        Ok((self.output.words(), faulted))
    }

    fn dispatch(
        &mut self,
        plan: &FramePlan,
        pixels: Option<Pictures<'_>>,
        session: &mut Session,
        hdr: Option<HdrTransfer>,
    ) -> Result<bool, String> {
        reap_retired_renderers();
        self.program_index = None;
        if self.size != (plan.output.width, plan.output.height) {
            return Err("renderer.busy: Vulkan frame dimensions changed".into());
        }
        if matches!(plan.output.domain, Domain::Mastered(_)) && self.targets.len() == 4 {
            let bytes = self.targets[0].info().range_;
            self.targets
                .push(Buffer::new(&self.device, bytes, 35, false)?);
        }
        let count = 1 + plan.layers.len() * ALL.len() + usize::from(hdr.is_some());
        let sampled = self
            .surface_program
            .as_ref()
            .map_or(1, |program| program.descriptors);
        self.batch.begin(
            &self.device,
            count as u32,
            &self.targets[0],
            &self.timing,
            sampled,
        )?;
        let (index, faulted) = self.compose_input(plan, pixels, session)?;
        let source = &self.targets[index];
        let values = Values::new(Shader::Present, self.size);
        colour::present(&values, plan.output.domain, session.intent());
        self.batch.dispatch(
            &self.pipelines,
            Shader::Present,
            self.size,
            [source, source, &self.output],
            values,
            None,
        )?;
        if let Some(transfer) = hdr {
            let values = Values::new(Shader::PresentHdr, self.size);
            values.integer(c"hdrTransfer", transfer as i32);
            self.batch.dispatch(
                &self.pipelines,
                Shader::PresentHdr,
                self.size,
                [source, source, &self.hdr_output],
                values,
                None,
            )?;
        }
        self.timing.end(self.batch.command());
        if let Some(sample) = &self.surface_sample {
            sample.ownership(self.batch.command(), self.device.adapter.family, false);
            self.batch.submit_surface(&self.device)?;
        } else {
            if self.strict {
                self.batch.submit_and_wait(&self.device, 5_000_000_000)?;
            } else {
                self.batch.submit(&self.device)?;
            }
        }
        self.shared_submissions.reap()?;
        self.program_index = Some(index);
        if let Some(sample) = self.timing.collect() {
            gpu_timing::publish(sample);
        }
        Ok(faulted)
    }

    fn compose_input(
        &mut self,
        plan: &FramePlan,
        pixels: Option<Pictures<'_>>,
        session: &mut Session,
    ) -> Result<(usize, bool), String> {
        if let Some(pixels) = pixels {
            return self.compose(plan, pixels, session);
        }
        let sample = self
            .surface_sample
            .as_ref()
            .ok_or("renderer.missing: Missing imported decoder buffer")?;
        sample.ownership(self.batch.command(), self.device.adapter.family, true);
        surface::compose::compose(self, plan, session)
    }

    pub fn argb(&mut self, plan: &FramePlan, pixels: &[i32]) -> Result<Vec<i32>, String> {
        let strict = self.strict;
        let mut session = Session::new(if strict {
            Intent::Export
        } else {
            Intent::Diagnostic
        });
        let argb = self.argb_in(plan, Pictures::Argb(pixels), &mut session)?;
        if strict {
            fault::publish(&session, || ())
                .map_err(|hold| hold.retry_reason().code().to_owned())?;
        }
        Ok(argb)
    }

    pub(crate) fn argb_in(
        &mut self,
        plan: &FramePlan,
        pixels: Pictures<'_>,
        session: &mut Session,
    ) -> Result<Vec<i32>, String> {
        let (rgba, _faulted) = self.draw(plan, pixels, session)?;
        Ok(rgba
            .iter()
            .map(|pixel| {
                let [r, g, b, a] = pixel.to_le_bytes();
                i32::from_le_bytes([b, g, r, a])
            })
            .collect())
    }
}

impl Backend for Renderer {
    type Texture = Pixels;

    fn backend(&self) -> fault::Backend {
        fault::Backend::Vulkan
    }

    fn exporting(&self) -> bool {
        self.strict
    }

    fn pass(
        &mut self,
        shader: Shader,
        params: &Params,
        source: Option<&Pixels>,
        stack: &Stack,
    ) -> Result<usize, String> {
        let sample = self
            .surface_sample
            .as_ref()
            .filter(|_| !params.adjustment && matches!(shader, Shader::Fit | Shader::Geometry));
        let values = Values::for_input(shader, self.size, sample.is_some());
        params.set(&values, shader, &mut self.assets)?;
        let next = (0..self.targets.len())
            .find(|i| !stack.protected().contains(i))
            .ok_or("renderer.unavailable: No free Vulkan target")?;
        let buffers = [stack.current, stack.reference(shader), next].map(|i| &self.targets[i]);
        if let Some(sample) = sample {
            let program = self
                .surface_program
                .as_ref()
                .ok_or("renderer.missing: Missing decoder sampler pipeline")?;
            sample.uniforms(&values);
            self.batch.dispatch(
                &program.pipelines,
                shader,
                self.size,
                buffers,
                values,
                Some(sample.image.view),
            )?;
            return Ok(next);
        }
        let asset = match shader {
            Shader::Curve => self.assets.curve.as_ref(),
            Shader::Look | Shader::Conversion => self.assets.cube(),
            Shader::Grain => self.assets.grain.as_ref(),
            _ => source,
        };
        let view = asset
            .map(|p| self.batch.upload(&self.device, p))
            .transpose()?;
        self.batch
            .dispatch(&self.pipelines, shader, self.size, buffers, values, view)?;
        Ok(next)
    }
}
