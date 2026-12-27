use super::super::{Device, Renderer};
use super::Sample;
use crate::media::ndk::surface_video::Picture;
use crate::monitor::HdrTransfer;
use crate::render::fault::Session;
use crate::render::gles::FramePlan;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

static HARDWARE_DISABLED: AtomicBool = AtomicBool::new(false);
static HARDWARE_FLIGHT: Mutex<()> = Mutex::new(());

impl Renderer {
    pub fn open_preview(size: (usize, usize), requested: bool) -> Result<Self, String> {
        if requested && HARDWARE_DISABLED.load(Ordering::Acquire) {
            crate::trace::decode_fallback(
                "Decoder-buffer submissions were disabled for this process",
            );
            return Self::open(size, false);
        }
        let device = Device::open_with_surface(requested)?;
        let enabled = device.surface_decode;
        match Self::create(device, size, false) {
            Err(reason) if enabled => {
                crate::trace::decode_fallback(&reason);
                Self::open(size, false)
            }
            result => result,
        }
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
            .map_err(|_| "Another hardware decoder frame is in flight")?;
        if !self.can_import_decoder() {
            return Err("Vulkan decoder-buffer import is unavailable".into());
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

    pub(crate) fn surface_output(&mut self, hdr: Option<HdrTransfer>) -> (&[u32], Option<&[u32]>) {
        (self.output.words(), hdr.map(|_| &*self.hdr_output.words()))
    }
}
