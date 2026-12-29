use super::device::{Device, TimestampClock};
use super::ffi::*;
use crate::render::gpu_timing::FrameGpuTime;
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::null;

const UNSUPPORTED: &str = "renderer.unavailable: The Vulkan compute queue records no timestamps";
const CREATE_FAILED: &str = "renderer.unavailable: Vulkan timestamp queries could not be created";
const STAMPS: u32 = 2;
const QUERY_POOL_CREATE_INFO: u32 = 11;
const QUERY_TYPE_TIMESTAMP: u32 = 2;
const STAGE_TOP_OF_PIPE: u32 = 0x1;
const STAGE_BOTTOM_OF_PIPE: u32 = 0x2000;
const RESULT_64_BIT: u32 = 0x1;

pub struct Timer {
    state: Result<Stamps, &'static str>,
}

struct Stamps {
    device: Handle,
    pool: Handle,
    clock: TimestampClock,
}

impl Timer {
    pub fn new(device: &Device) -> Self {
        Self {
            state: Stamps::create(device),
        }
    }

    pub fn begin(&self, cmd: Handle) {
        if let Ok(stamps) = &self.state {
            unsafe {
                vkCmdResetQueryPool(cmd, stamps.pool, 0, STAMPS);
                vkCmdWriteTimestamp(cmd, STAGE_TOP_OF_PIPE, stamps.pool, 0);
            }
        }
    }

    pub fn end(&self, cmd: Handle) {
        if let Ok(stamps) = &self.state {
            unsafe { vkCmdWriteTimestamp(cmd, STAGE_BOTTOM_OF_PIPE, stamps.pool, 1) };
        }
    }

    pub fn collect(&self) -> Option<FrameGpuTime> {
        match &self.state {
            Ok(stamps) => stamps.elapsed_ns().map(FrameGpuTime::Measured),
            Err(reason) => Some(FrameGpuTime::Unavailable(reason)),
        }
    }
}

impl Stamps {
    fn create(device: &Device) -> Result<Self, &'static str> {
        let clock = device.adapter.clock.ok_or(UNSUPPORTED)?;
        let info = QueryPoolCreateInfo {
            s_type: QUERY_POOL_CREATE_INFO,
            p_next: null(),
            flags: 0,
            query_type: QUERY_TYPE_TIMESTAMP,
            query_count: STAMPS,
            pipeline_statistics: 0,
        };
        let mut pool = 0;
        if unsafe { vkCreateQueryPool(device.raw, &info, null(), &mut pool) } != 0 {
            return Err(CREATE_FAILED);
        }
        Ok(Self {
            device: device.raw,
            pool,
            clock,
        })
    }

    fn elapsed_ns(&self) -> Option<u64> {
        let mut stamps = [0u64; STAMPS as usize];
        let code = unsafe {
            vkGetQueryPoolResults(
                self.device,
                self.pool,
                0,
                STAMPS,
                size_of::<[u64; STAMPS as usize]>(),
                stamps.as_mut_ptr().cast::<c_void>(),
                size_of::<u64>() as u64,
                RESULT_64_BIT,
            )
        };
        (code == 0).then(|| self.ticks_to_ns(stamps[1].wrapping_sub(stamps[0])))
    }

    fn ticks_to_ns(&self, ticks: u64) -> u64 {
        let mask = u64::MAX >> (64 - self.clock.valid_bits);
        ((ticks & mask) as f64 * f64::from(self.clock.period_ns)) as u64
    }
}

impl Drop for Stamps {
    fn drop(&mut self) {
        unsafe { vkDestroyQueryPool(self.device, self.pool, null()) };
    }
}
