mod batch;
mod device;
mod external;
mod ffi;
mod memory;
mod pipelines;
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
        Some(format!("{reason}; the compositor uploads CPU pixels")),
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
        .ok_or("Vulkan frame exceeds core buffer limits")?;
    let output = Buffer::new(device, count as u64 * 4, 32, true)?;
    let hdr_output = Buffer::new(device, count as u64 * 4, 32, true)?;
    let targets: Vec<Buffer> = (0..4)
        .map(|_| Buffer::new(device, count as u64 * 16, 34, false))
        .collect::<Result<_, _>>()?;
    Ok((output, hdr_output, targets))
}

pub struct Renderer {
    batch: Batch,
    pipelines: Pipelines,
    targets: Vec<Buffer>,
    output: Buffer,
    hdr_output: Buffer,
    assets: Assets<Pixels>,
    size: (usize, usize),
    strict: bool,
    timing: Timer,
    device: Device,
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
        self.batch.begin(&self.device, 1, &readback, &self.timing)?;
        self.batch.read_back(&self.device, &source, &readback)?;
        self.batch.submit(self.device.queue)?;
        Ok(readback.words().iter().map(|&word| word as i32).collect())
    }

    fn create(device: Device, size: (usize, usize), strict: bool) -> Result<Self, String> {
        let pipelines = Pipelines::create(device.raw)?;
        let (output, hdr_output, targets) = frame_buffers(&device, size)?;
        let batch = Batch::new(&device)?;
        let timing = Timer::new(&device);
        Ok(Self {
            batch,
            pipelines,
            targets,
            output,
            hdr_output,
            assets: Assets::default(),
            size,
            strict,
            timing,
            device,
        })
    }

    pub fn resize(&mut self, size: (usize, usize)) -> Result<(), String> {
        let (output, hdr_output, targets) = frame_buffers(&self.device, size)?;
        self.output = output;
        self.hdr_output = hdr_output;
        self.targets = targets;
        self.size = size;
        Ok(())
    }

    pub fn preload(&mut self, lut: &crate::render::Lut3d) -> Result<(), String> {
        self.assets.preload(lut)
    }

    pub(crate) fn draw(
        &mut self,
        plan: &FramePlan,
        pixels: Pictures<'_>,
        session: &mut Session,
    ) -> Result<(&[u32], bool), String> {
        let faulted = self.dispatch(plan, pixels, session, None)?;
        Ok((self.output.words(), faulted))
    }

    pub(crate) fn draw_hdr(
        &mut self,
        plan: &FramePlan,
        pixels: Pictures<'_>,
        session: &mut Session,
        transfer: HdrTransfer,
    ) -> Result<(&[u32], &[u32], bool), String> {
        let faulted = self.dispatch(plan, pixels, session, Some(transfer))?;
        Ok((self.output.words(), self.hdr_output.words(), faulted))
    }

    fn dispatch(
        &mut self,
        plan: &FramePlan,
        pixels: Pictures<'_>,
        session: &mut Session,
        hdr: Option<HdrTransfer>,
    ) -> Result<bool, String> {
        if self.size != (plan.output.width, plan.output.height) {
            return Err("Vulkan frame dimensions changed".into());
        }
        if matches!(plan.output.domain, Domain::Mastered(_)) && self.targets.len() == 4 {
            let bytes = self.targets[0].info().range_;
            self.targets
                .push(Buffer::new(&self.device, bytes, 34, false)?);
        }
        let count = 1 + plan.layers.len() * ALL.len() + usize::from(hdr.is_some());
        self.batch
            .begin(&self.device, count as u32, &self.targets[0], &self.timing)?;
        let (index, faulted) = self.compose(plan, pixels, session)?;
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
        self.batch.submit(self.device.queue)?;
        if let Some(sample) = self.timing.collect() {
            gpu_timing::publish(sample);
        }
        Ok(faulted)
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
            fault::publish(&session, || ()).map_err(|hold| hold.retry_reason())?;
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
        let values = Values::new(shader, self.size);
        params.set(&values, shader, &mut self.assets)?;
        let asset = match shader {
            Shader::Curve => self.assets.curve.as_ref(),
            Shader::Look | Shader::Conversion => self.assets.cube(),
            Shader::Grain => self.assets.grain.as_ref(),
            _ => source,
        };
        let view = asset
            .map(|p| self.batch.upload(&self.device, p))
            .transpose()?;
        let next = (0..self.targets.len())
            .find(|i| !stack.protected().contains(i))
            .ok_or("No free Vulkan target")?;
        let buffers = [stack.current, stack.reference(shader), next].map(|i| &self.targets[i]);
        self.batch
            .dispatch(&self.pipelines, shader, self.size, buffers, values, view)?;
        Ok(next)
    }
}
