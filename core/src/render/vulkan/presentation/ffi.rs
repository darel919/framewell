use super::super::ffi::Handle;
use std::ffi::c_void;

pub const RGBA8_UNORM: u32 = 37;
pub const A2B10G10R10_UNORM: u32 = 64;
pub const SRGB_NONLINEAR: u32 = 0;
pub const HDR10_ST2084: u32 = 1_000_104_008;
pub const HDR10_HLG: u32 = 1_000_104_010;
pub const TRANSFER_DST: u32 = 2;
pub const OPAQUE: u32 = 1;
pub const IDENTITY: u32 = 1;
pub const FIFO: u32 = 2;
pub const NOT_READY: i32 = 1;
pub const TIMEOUT: i32 = 2;
pub const SUBOPTIMAL: i32 = 1_000_001_003;
pub const PRESENT_TIMES_INFO: u32 = 1_000_092_000;

#[repr(C)]
pub struct AndroidSurfaceInfo {
    pub s_type: u32,
    pub next: *const c_void,
    pub flags: u32,
    pub window: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Extent {
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
pub struct Capabilities {
    pub min_count: u32,
    pub max_count: u32,
    pub current: Extent,
    pub min: Extent,
    pub max: Extent,
    pub max_layers: u32,
    pub transforms: u32,
    pub current_transform: u32,
    pub alpha: u32,
    pub usage: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Format {
    pub format: u32,
    pub colour_space: u32,
}

#[repr(C)]
pub struct SwapchainInfo {
    pub s_type: u32,
    pub next: *const c_void,
    pub flags: u32,
    pub surface: Handle,
    pub min_count: u32,
    pub format: u32,
    pub colour_space: u32,
    pub extent: Extent,
    pub layers: u32,
    pub usage: u32,
    pub sharing: u32,
    pub family_count: u32,
    pub families: *const u32,
    pub transform: u32,
    pub alpha: u32,
    pub mode: u32,
    pub clipped: u32,
    pub old: Handle,
}

#[repr(C)]
pub struct PresentInfo {
    pub s_type: u32,
    pub next: *const c_void,
    pub wait_count: u32,
    pub waits: *const Handle,
    pub count: u32,
    pub swapchains: *const Handle,
    pub indices: *const u32,
    pub results: *mut i32,
}

#[repr(C)]
pub struct PresentTime {
    pub present_id: u32,
    pub desired_time: u64,
}

#[repr(C)]
pub struct PresentTimesInfo {
    pub s_type: u32,
    pub next: *const c_void,
    pub count: u32,
    pub times: *const PresentTime,
}

#[repr(C)]
pub struct SemaphoreInfo {
    pub s_type: u32,
    pub next: *const c_void,
    pub flags: u32,
}

#[link(name = "vulkan")]
unsafe extern "C" {
    pub fn vkQueueWaitIdle(queue: Handle) -> i32;
    pub fn vkCreateAndroidSurfaceKHR(
        instance: Handle,
        info: *const AndroidSurfaceInfo,
        allocator: *const c_void,
        surface: *mut Handle,
    ) -> i32;
    pub fn vkDestroySurfaceKHR(instance: Handle, surface: Handle, allocator: *const c_void);
    pub fn vkGetPhysicalDeviceSurfaceSupportKHR(
        physical: Handle,
        family: u32,
        surface: Handle,
        supported: *mut u32,
    ) -> i32;
    pub fn vkGetPhysicalDeviceSurfaceCapabilitiesKHR(
        physical: Handle,
        surface: Handle,
        caps: *mut Capabilities,
    ) -> i32;
    pub fn vkGetPhysicalDeviceSurfaceFormatsKHR(
        physical: Handle,
        surface: Handle,
        count: *mut u32,
        formats: *mut Format,
    ) -> i32;
    pub fn vkCreateSwapchainKHR(
        device: Handle,
        info: *const SwapchainInfo,
        allocator: *const c_void,
        swapchain: *mut Handle,
    ) -> i32;
    pub fn vkDestroySwapchainKHR(device: Handle, swapchain: Handle, allocator: *const c_void);
    pub fn vkGetSwapchainImagesKHR(
        device: Handle,
        swapchain: Handle,
        count: *mut u32,
        images: *mut Handle,
    ) -> i32;
    pub fn vkCreateSemaphore(
        device: Handle,
        info: *const SemaphoreInfo,
        allocator: *const c_void,
        semaphore: *mut Handle,
    ) -> i32;
    pub fn vkDestroySemaphore(device: Handle, semaphore: Handle, allocator: *const c_void);
    pub fn vkAcquireNextImageKHR(
        device: Handle,
        swapchain: Handle,
        timeout: u64,
        semaphore: Handle,
        fence: Handle,
        index: *mut u32,
    ) -> i32;
    pub fn vkQueuePresentKHR(queue: Handle, info: *const PresentInfo) -> i32;
}
