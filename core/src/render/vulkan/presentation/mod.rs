mod ffi;
mod transfer;

use self::ffi::*;
use super::device::{Device, Lifetime, check};
use super::ffi::Handle;
use super::{Batch, Buffer, Window};
use crate::monitor::HdrTransfer;
use std::ffi::c_void;
use std::mem::zeroed;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;

const DISPLAY_WAIT_NS: u64 = 30_000_000;
const ENCODER_WAIT_NS: u64 = 5_000_000_000;

static RETIREMENT_IN_FLIGHT: AtomicBool = AtomicBool::new(false);
static RETIREMENT: OnceLock<Mutex<Option<Presentation>>> = OnceLock::new();

#[derive(Clone, Copy)]
pub enum Delivery {
    Display,
    Encoder { time_us: i64, data_space: i32 },
}

impl Delivery {
    fn wait_ns(self) -> u64 {
        match self {
            Self::Display => DISPLAY_WAIT_NS,
            Self::Encoder { .. } => ENCODER_WAIT_NS,
        }
    }
}

pub(super) struct Presentation {
    instance: Handle,
    device: Handle,
    queue: Handle,
    lifetime: Arc<Lifetime>,
    native_window: usize,
    surface: Handle,
    swapchain: Handle,
    acquired: Handle,
    images: Vec<Handle>,
    extent: Extent,
    timing: bool,
    serial: u32,
    stale: bool,
    pending_present: Option<(u32, i32, Delivery)>,
    hdr: Option<HdrTransfer>,
    presented: bool,
}

impl Presentation {
    pub(super) fn retire(presentation: Self) -> Result<(), (String, Option<Self>)> {
        Self::admit_retirement(presentation)?;
        if let Err(error) = Self::spawn_retirement() {
            let reason = format!(
                "renderer.unavailable: Could not start safe Vulkan presentation retirement ({error})"
            );
            crate::trace::present_fallback(&reason);
            return Err((reason, None));
        }
        Ok(())
    }

    fn admit_retirement(presentation: Self) -> Result<(), (String, Option<Self>)> {
        if RETIREMENT_IN_FLIGHT
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Err((
                "renderer.busy: Vulkan presentation retirement is in progress".into(),
                Some(presentation),
            ));
        }
        let retirement = RETIREMENT.get_or_init(|| Mutex::new(None));
        let mut current = match retirement.lock() {
            Ok(current) => current,
            Err(_) => {
                RETIREMENT_IN_FLIGHT.store(false, Ordering::Release);
                return Err((
                    "renderer.unavailable: Vulkan presentation retirement is unavailable".into(),
                    Some(presentation),
                ));
            }
        };
        if current.is_some() {
            drop(current);
            RETIREMENT_IN_FLIGHT.store(false, Ordering::Release);
            return Err((
                "renderer.busy: Vulkan presentation retirement is in progress".into(),
                Some(presentation),
            ));
        }
        *current = Some(presentation);
        drop(current);
        Ok(())
    }

    fn spawn_retirement() -> Result<(), std::io::Error> {
        thread::Builder::new()
            .name("framewell-vulkan-present-retirement".into())
            .spawn(Self::complete_retirement)
            .map(|_| ())
    }

    fn complete_retirement() {
        let completion = RETIREMENT.get().and_then(|retirement| {
            let current = retirement.lock().ok()?;
            let presentation = current.as_ref()?;
            let _queue = presentation.lifetime.queue_lock().ok()?;
            Some(unsafe { vkQueueWaitIdle(presentation.queue) })
        });
        if matches!(completion, Some(0 | -4)) && Self::release_retired_presentation() {
            return;
        }
        let reason = match completion {
            Some(status) => format!(
                "renderer.unavailable: Vulkan did not confirm retired presentation completion ({status})"
            ),
            None => {
                "renderer.unavailable: Vulkan presentation retirement could not complete safely"
                    .into()
            }
        };
        crate::trace::present_fallback(&reason);
    }

    fn release_retired_presentation() -> bool {
        let Some(retirement) = RETIREMENT.get() else {
            return false;
        };
        let Ok(mut current) = retirement.lock() else {
            return false;
        };
        let presentation = current.take();
        drop(current);
        drop(presentation);
        RETIREMENT_IN_FLIGHT.store(false, Ordering::Release);
        true
    }

    pub fn open(
        device: &Device,
        window: &Window,
        size: (usize, usize),
        hdr: Option<HdrTransfer>,
    ) -> Result<Self, String> {
        let mut state = Self {
            instance: device.adapter.instance,
            device: device.raw,
            queue: device.queue,
            lifetime: device.lifetime(),
            native_window: window.retain(),
            surface: 0,
            swapchain: 0,
            acquired: 0,
            images: Vec::new(),
            extent: Extent {
                width: size.0 as u32,
                height: size.1 as u32,
            },
            timing: device.display_timing,
            serial: 0,
            stale: false,
            pending_present: None,
            hdr,
            presented: false,
        };
        let info = AndroidSurfaceInfo {
            s_type: 1_000_008_000,
            next: null(),
            flags: 0,
            window: window.raw(),
        };
        check(
            unsafe { vkCreateAndroidSurfaceKHR(state.instance, &info, null(), &mut state.surface) },
            "Android surface",
        )?;
        state.configure(device)?;
        let info = SemaphoreInfo {
            s_type: 9,
            next: null(),
            flags: 0,
        };
        check(
            unsafe { vkCreateSemaphore(state.device, &info, null(), &mut state.acquired) },
            "image acquisition semaphore",
        )?;
        Ok(state)
    }

    pub fn hdr(&self) -> Option<HdrTransfer> {
        self.hdr
    }

    pub fn hdr_presented(&self) -> bool {
        self.presented
    }

    fn configure(&mut self, device: &Device) -> Result<(), String> {
        let physical = device.adapter.physical;
        let mut supported = 0;
        check(
            unsafe {
                vkGetPhysicalDeviceSurfaceSupportKHR(
                    physical,
                    device.adapter.family,
                    self.surface,
                    &mut supported,
                )
            },
            "presentation support",
        )?;
        if supported == 0 {
            return Err(
                "renderer.unsupported: Vulkan compute queue cannot present to this window".into(),
            );
        }
        let mut caps = unsafe { zeroed() };
        check(
            unsafe { vkGetPhysicalDeviceSurfaceCapabilitiesKHR(physical, self.surface, &mut caps) },
            "surface capabilities",
        )?;
        self.check_surface(&caps)?;
        let format = self.surface_format(physical)?;
        self.create_swapchain(&caps, format)
    }

    fn check_surface(&self, caps: &Capabilities) -> Result<(), String> {
        let Extent { width, height } = self.extent;
        if caps.usage & TRANSFER_DST == 0
            || caps.alpha & OPAQUE == 0
            || caps.transforms & IDENTITY == 0
            || (caps.current.width != u32::MAX && caps.current != self.extent)
            || !(caps.min.width..=caps.max.width).contains(&width)
            || !(caps.min.height..=caps.max.height).contains(&height)
        {
            return Err(
                "renderer.unsupported: Vulkan window cannot present the preview geometry and opaque output".into(),
            );
        }
        Ok(())
    }

    fn surface_format(&self, physical: Handle) -> Result<Format, String> {
        let formats = entries(|count, values| unsafe {
            vkGetPhysicalDeviceSurfaceFormatsKHR(physical, self.surface, count, values)
        })?;
        let (wanted, missing) = match self.hdr {
            None => (
                Format {
                    format: RGBA8_UNORM,
                    colour_space: SRGB_NONLINEAR,
                },
                "renderer.unsupported: Vulkan window cannot present RGBA8 with the sRGB transfer",
            ),
            Some(transfer) => (
                Format {
                    format: A2B10G10R10_UNORM,
                    colour_space: colour_space(transfer),
                },
                "renderer.hdr: Vulkan window cannot present 10-bit BT.2020 HDR",
            ),
        };
        formats
            .into_iter()
            .find(|offered| {
                offered.format == wanted.format && offered.colour_space == wanted.colour_space
            })
            .ok_or_else(|| missing.into())
    }

    fn create_swapchain(&mut self, caps: &Capabilities, format: Format) -> Result<(), String> {
        let info = SwapchainInfo {
            s_type: 1_000_001_000,
            next: null(),
            flags: 0,
            surface: self.surface,
            min_count: caps.min_count,
            format: format.format,
            colour_space: format.colour_space,
            extent: self.extent,
            layers: 1,
            usage: TRANSFER_DST,
            sharing: 0,
            family_count: 0,
            families: null(),
            transform: IDENTITY,
            alpha: OPAQUE,
            mode: FIFO,
            clipped: 1,
            old: 0,
        };
        check(
            unsafe { vkCreateSwapchainKHR(self.device, &info, null(), &mut self.swapchain) },
            "swapchain",
        )?;
        self.images = entries(|count, values| unsafe {
            vkGetSwapchainImagesKHR(self.device, self.swapchain, count, values)
        })?;
        Ok(())
    }

    pub fn present(
        &mut self,
        window: &Window,
        batch: &mut Batch,
        device: &Device,
        output: &Buffer,
        delivery: Delivery,
    ) -> Result<(), String> {
        if self.stale {
            return Err("renderer.busy: Vulkan window geometry changed".into());
        }
        if matches!(delivery, Delivery::Encoder { .. }) && !self.timing {
            return Err("renderer.failed: Vulkan encoder presentation needs display timing".into());
        }
        if let Some((index, acquire, pending_delivery)) = self.pending_present {
            batch.complete(pending_delivery.wait_ns())?;
            self.pending_present = None;
            return self.queue(window, device, index, acquire, pending_delivery);
        }
        batch.complete(delivery.wait_ns())?;
        let mut index = 0;
        let status = unsafe {
            vkAcquireNextImageKHR(
                self.device,
                self.swapchain,
                delivery.wait_ns(),
                self.acquired,
                0,
                &mut index,
            )
        };
        if matches!(status, NOT_READY | TIMEOUT) {
            return match delivery {
                Delivery::Display => Ok(()),
                Delivery::Encoder { .. } => Err(
                    "renderer.unsupported: Vulkan encoder surface did not release a buffer".into(),
                ),
            };
        }
        if status != SUBOPTIMAL {
            check(status, "acquire window image")?;
        }
        let image = *self
            .images
            .get(index as usize)
            .ok_or("renderer.invalid: Invalid Vulkan window image")?;
        if let Err(error) = transfer::copy(
            batch,
            device,
            output,
            image,
            self.extent,
            self.acquired,
            delivery.wait_ns(),
        ) {
            if batch.completion_pending() {
                self.pending_present = Some((index, status, delivery));
            }
            return Err(error);
        }
        self.queue(window, device, index, status, delivery)
    }

    fn queue(
        &mut self,
        window: &Window,
        device: &Device,
        index: u32,
        acquire: i32,
        delivery: Delivery,
    ) -> Result<(), String> {
        let stamp = match delivery {
            Delivery::Display => None,
            Delivery::Encoder {
                time_us,
                data_space,
            } => {
                window.set_data_space(data_space)?;
                self.serial = self.serial.wrapping_add(1).max(1);
                Some(PresentTime {
                    present_id: self.serial,
                    desired_time: time_us.max(0) as u64 * 1_000,
                })
            }
        };
        let times = stamp.as_ref().map(|time| PresentTimesInfo {
            s_type: PRESENT_TIMES_INFO,
            next: null(),
            count: 1,
            times: time,
        });
        let chain: *const c_void = times
            .as_ref()
            .map_or(null(), |times| (times as *const PresentTimesInfo).cast());
        let info = PresentInfo {
            s_type: 1_000_001_001,
            next: chain,
            wait_count: 0,
            waits: null(),
            count: 1,
            swapchains: &self.swapchain,
            indices: &index,
            results: null_mut(),
        };
        let _queue = device.queue_lock()?;
        let post = unsafe { vkQueuePresentKHR(device.queue, &info) };
        drop(_queue);
        self.stale = acquire == SUBOPTIMAL || post == SUBOPTIMAL;
        if post != SUBOPTIMAL {
            check(post, "present window image")?;
        }
        if let Some(transfer) = self.hdr {
            window.confirm_hdr(transfer)?;
            self.presented = true;
        }
        Ok(())
    }
}

fn colour_space(transfer: HdrTransfer) -> u32 {
    match transfer {
        HdrTransfer::Pq => HDR10_ST2084,
        HdrTransfer::Hlg => HDR10_HLG,
    }
}

fn entries<T: Copy + Default>(query: impl Fn(*mut u32, *mut T) -> i32) -> Result<Vec<T>, String> {
    let mut count = 0;
    check(query(&mut count, null_mut()), "count surface entries")?;
    if !(1..=4096).contains(&count) {
        return Err("renderer.invalid: Invalid Vulkan surface entry count".into());
    }
    let mut values = vec![T::default(); count as usize];
    check(
        query(&mut count, values.as_mut_ptr()),
        "read surface entries",
    )?;
    values.truncate(count as usize);
    Ok(values)
}

impl Drop for Presentation {
    fn drop(&mut self) {
        unsafe {
            if self.acquired != 0 {
                vkDestroySemaphore(self.device, self.acquired, null());
            }
            if self.swapchain != 0 {
                vkDestroySwapchainKHR(self.device, self.swapchain, null());
            }
            if self.surface != 0 {
                vkDestroySurfaceKHR(self.instance, self.surface, null());
            }
        }
        Window::release_retained(self.native_window);
    }
}
