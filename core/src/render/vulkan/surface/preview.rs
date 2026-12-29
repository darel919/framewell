use super::super::window::BT709_LIMITED;
use super::super::{
    Device, Renderer, Window,
    presentation::{Delivery, Presentation},
};
use super::Sample;
use crate::media::ndk::surface_video::Picture;
use crate::monitor::HdrTransfer;
use crate::render::fault::Session;
use crate::render::gles::FramePlan;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

static HARDWARE_DISABLED: AtomicBool = AtomicBool::new(false);
static HARDWARE_FLIGHT: Mutex<()> = Mutex::new(());
const MAX_SCOPE_PIXELS: usize = 1 << 20;
const SCOPE_COMPLETION_TIMEOUT_NS: u64 = 1_000_000_000;

impl Renderer {
    pub fn open_preview(size: (usize, usize), requested: bool) -> Result<Self, String> {
        Self::preview(size, requested, false)
    }

    pub fn open_window(
        size: (usize, usize),
        decode: bool,
        window: &Window,
        hdr: Option<HdrTransfer>,
    ) -> Result<Self, String> {
        let mut renderer = Self::preview(size, decode, true)?;
        renderer.start_presentation(window, hdr)?;
        Ok(renderer)
    }

    pub fn open_export(size: (usize, usize), window: &Window) -> Result<Self, String> {
        let device = Device::open_presenting(false)?;
        if !device.display_timing {
            return Err("renderer.failed: Vulkan encoder presentation needs display timing".into());
        }
        let mut renderer = Self::create(device, size, true)?;
        renderer.presentation = Some(Presentation::open(&renderer.device, window, size, None)?);
        window.set_data_space(BT709_LIMITED)?;
        Ok(renderer)
    }

    fn preview(size: (usize, usize), decode: bool, present: bool) -> Result<Self, String> {
        let requested = decode && !HARDWARE_DISABLED.load(Ordering::Acquire);
        if decode && !requested {
            crate::trace::decode_fallback(
                "renderer.unsupported: Decoder-buffer submissions were disabled for this process",
            );
        }
        let device = if present {
            Device::open_presenting(requested)?
        } else {
            Device::open_with_surface(requested)?
        };
        let enabled = device.surface_decode;
        match Self::create(device, size, false) {
            Err(reason) if enabled => {
                crate::trace::decode_fallback(&reason);
                Self::preview(size, false, present)
            }
            result => result,
        }
    }

    pub fn start_presentation(
        &mut self,
        window: &Window,
        hdr: Option<HdrTransfer>,
    ) -> Result<(), String> {
        self.stop_presentation()?;
        window.resize(self.size)?;
        self.presentation = Some(Presentation::open(&self.device, window, self.size, hdr)?);
        Ok(())
    }

    pub fn presentation_hdr(&self) -> Option<HdrTransfer> {
        self.presentation
            .as_ref()
            .and_then(|presentation| presentation.hdr())
    }

    pub fn hdr_presented(&self) -> bool {
        self.presentation
            .as_ref()
            .is_some_and(|presentation| presentation.hdr_presented())
    }

    pub fn stop_presentation(&mut self) -> Result<(), String> {
        if let Some(presentation) = self.presentation.take() {
            match Presentation::retire(presentation) {
                Ok(()) => Ok(()),
                Err((reason, Some(presentation))) => {
                    self.presentation = Some(presentation);
                    Err(reason)
                }
                Err((reason, None)) => Err(reason),
            }
        } else {
            Ok(())
        }
    }

    pub fn presenting(&self) -> bool {
        self.presentation.is_some()
    }

    pub fn present(&mut self, window: &Window) -> Result<(), String> {
        let source = if self.presentation_hdr().is_some() {
            &self.hdr_output
        } else {
            &self.output
        };
        self.presentation
            .as_mut()
            .ok_or("renderer.unavailable: Vulkan window presentation is unavailable")?
            .present(
                window,
                &mut self.batch,
                &self.device,
                source,
                Delivery::Display,
            )
    }

    pub(crate) fn encode_frame(
        &mut self,
        window: &Window,
        plan: &FramePlan,
        pixels: super::super::Pictures<'_>,
        time_us: i64,
        session: &mut Session,
    ) -> Result<(), String> {
        self.dispatch(plan, Some(pixels), session, None)?;
        self.presentation
            .as_mut()
            .ok_or("renderer.unavailable: Vulkan export surface is unavailable")?
            .present(
                window,
                &mut self.batch,
                &self.device,
                &self.output,
                Delivery::Encoder {
                    time_us,
                    data_space: BT709_LIMITED,
                },
            )
    }

    pub(crate) fn draw_preview(
        &mut self,
        plan: &FramePlan,
        pixels: super::super::Pictures<'_>,
        session: &mut Session,
        hdr: Option<HdrTransfer>,
    ) -> Result<bool, String> {
        self.dispatch(plan, Some(pixels), session, hdr)
    }

    pub fn can_import_decoder(&self) -> bool {
        self.device.surface_decode && !HARDWARE_DISABLED.load(Ordering::Acquire)
    }

    pub fn decoder_device_lost(&self) -> bool {
        self.batch.decoder_device_lost
    }

    pub fn pending_decoder(&self) -> bool {
        self.batch.pending()
    }

    pub fn poll_decoder(&mut self) -> bool {
        let _ = self.batch.finish_surface(0);
        !self.batch.pending()
    }

    pub(crate) fn draw_surface(
        &mut self,
        plan: &FramePlan,
        picture: Picture,
        session: &mut Session,
        hdr: Option<HdrTransfer>,
    ) -> Result<bool, String> {
        let _flight = HARDWARE_FLIGHT
            .try_lock()
            .map_err(|_| "renderer.busy: Another hardware decoder frame is in flight")?;
        if !self.can_import_decoder() {
            return Err("renderer.unavailable: Vulkan decoder-buffer import is unavailable".into());
        }
        self.surface_sample = Some(Sample::import(
            &self.device,
            picture,
            &mut self.surface_program,
        )?);
        let result = self.dispatch(plan, None, session, hdr);
        if self.batch.pending() || self.batch.decoder_device_lost {
            HARDWARE_DISABLED.store(true, Ordering::Release);
        }
        if !self.batch.pending() {
            self.surface_sample = None;
        }
        result
    }

    pub(crate) fn program_words(&mut self) -> Result<&[u32], String> {
        if !self.shared_submissions.ready()? {
            return Err("renderer.busy: Vulkan Program copy is still in flight".into());
        }
        let source = self
            .program_index
            .and_then(|index| self.targets.get(index))
            .ok_or("renderer.unavailable: No completed Vulkan Program frame")?;
        if self.program_readback.is_none() {
            self.program_readback = Some(super::super::Buffer::new(
                &self.device,
                (self.size.0 * self.size.1 * 16) as u64,
                2,
                true,
            )?);
        }
        let readback = self
            .program_readback
            .as_mut()
            .ok_or("renderer.missing: Missing Program copy buffer")?;
        self.batch.begin_commands()?;
        self.batch.copy_program(source, readback);
        self.batch.submit_and_wait(&self.device, 5_000_000_000)?;
        Ok(readback.words())
    }

    pub(crate) fn surface_output(
        &mut self,
        hdr: Option<HdrTransfer>,
    ) -> Result<(&[u32], Option<&[u32]>), String> {
        self.batch.ensure_complete()?;
        Ok((self.output.words(), hdr.map(|_| &*self.hdr_output.words())))
    }

    pub(crate) fn scope_output_words(
        &mut self,
        hdr: Option<HdrTransfer>,
    ) -> Result<Vec<u32>, String> {
        let count = self
            .size
            .0
            .checked_mul(self.size.1)
            .filter(|count| *count > 0 && *count <= MAX_SCOPE_PIXELS)
            .ok_or("renderer.limit: Vulkan scope exceeds its pixel limit")?;
        if self.program_index.is_none() {
            return Err("renderer.unavailable: No rendered Vulkan Program frame".into());
        }
        self.batch.complete(SCOPE_COMPLETION_TIMEOUT_NS)?;
        let (output, hdr_output) = self.surface_output(hdr)?;
        let words = match hdr {
            Some(_) => hdr_output
                .ok_or("renderer.unavailable: Vulkan HDR Program output is unavailable")?,
            None => output,
        };
        if words.len() != count {
            return Err("renderer.failed: Vulkan Program output has invalid dimensions".into());
        }
        Ok(words.to_vec())
    }
}
