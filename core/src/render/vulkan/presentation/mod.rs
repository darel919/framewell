mod ffi;
mod transfer;

use self::ffi::*;
use super::device::{Device, check};
use super::ffi::Handle;
use super::{Batch, Buffer, Window};
use std::ffi::c_void;
use std::mem::zeroed;
use std::ptr::{null, null_mut};

const DISPLAY_WAIT_NS: u64 = 30_000_000;
const ENCODER_WAIT_NS: u64 = 5_000_000_000;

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
    surface: Handle,
    swapchain: Handle,
    acquired: Handle,
    images: Vec<Handle>,
    extent: Extent,
    timing: bool,
    serial: u32,
    stale: bool,
}

impl Presentation {
    pub fn open(device: &Device, window: &Window, size: (usize, usize)) -> Result<Self, String> {
        let mut state = Self {
            instance: device.adapter.instance,
            device: device.raw,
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
            return Err("Vulkan compute queue cannot present to this window".into());
        }
        let mut caps = unsafe { zeroed() };
        check(
            unsafe { vkGetPhysicalDeviceSurfaceCapabilitiesKHR(physical, self.surface, &mut caps) },
            "surface capabilities",
        )?;
        self.check_surface(physical, &caps)?;
        self.create_swapchain(&caps)
    }

    fn check_surface(&self, physical: Handle, caps: &Capabilities) -> Result<(), String> {
        let Extent { width, height } = self.extent;
        if caps.usage & TRANSFER_DST == 0
            || caps.alpha & OPAQUE == 0
            || caps.transforms & IDENTITY == 0
            || (caps.current.width != u32::MAX && caps.current != self.extent)
            || !(caps.min.width..=caps.max.width).contains(&width)
            || !(caps.min.height..=caps.max.height).contains(&height)
        {
            return Err(
                "Vulkan window cannot present the preview geometry and opaque RGBA8".into(),
            );
        }
        let formats = entries(|count, values| unsafe {
            vkGetPhysicalDeviceSurfaceFormatsKHR(physical, self.surface, count, values)
        })?;
        if !formats
            .iter()
            .any(|f| f.format == RGBA8_UNORM && f.colour_space == SRGB_NONLINEAR)
        {
            return Err("Vulkan window cannot present RGBA8 with the sRGB transfer".into());
        }
        Ok(())
    }

    fn create_swapchain(&mut self, caps: &Capabilities) -> Result<(), String> {
        let info = SwapchainInfo {
            s_type: 1_000_001_000,
            next: null(),
            flags: 0,
            surface: self.surface,
            min_count: caps.min_count,
            format: RGBA8_UNORM,
            colour_space: SRGB_NONLINEAR,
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
        batch: &Batch,
        device: &Device,
        output: &Buffer,
        delivery: Delivery,
    ) -> Result<(), String> {
        if self.stale {
            return Err("Vulkan window geometry changed".into());
        }
        if matches!(delivery, Delivery::Encoder { .. }) && !self.timing {
            return Err("Vulkan encoder presentation needs display timing".into());
        }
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
                Delivery::Encoder { .. } => {
                    Err("Vulkan encoder surface did not release a buffer".into())
                }
            };
        }
        if status != SUBOPTIMAL {
            check(status, "acquire window image")?;
        }
        let image = *self
            .images
            .get(index as usize)
            .ok_or("Invalid Vulkan window image")?;
        transfer::copy(batch, device, output, image, self.extent, self.acquired)?;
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
        let post = unsafe { vkQueuePresentKHR(device.queue, &info) };
        self.stale = acquire == SUBOPTIMAL || post == SUBOPTIMAL;
        if post != SUBOPTIMAL {
            check(post, "present window image")?;
        }
        Ok(())
    }
}

fn entries<T: Copy + Default>(query: impl Fn(*mut u32, *mut T) -> i32) -> Result<Vec<T>, String> {
    let mut count = 0;
    check(query(&mut count, null_mut()), "count surface entries")?;
    if !(1..=4096).contains(&count) {
        return Err("Invalid Vulkan surface entry count".into());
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
    }
}
