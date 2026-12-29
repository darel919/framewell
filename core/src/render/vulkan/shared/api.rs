use super::super::ffi::*;
use std::ffi::c_void;
use std::mem::zeroed;
use std::ptr::{from_mut, null};

pub const OPAQUE_FD: u32 = 1;
pub type GetFd = unsafe extern "C" fn(Handle, *const FdInfo, *mut i32) -> i32;

#[repr(C)]
pub struct ExportInfo {
    pub s_type: u32,
    pub next: *const c_void,
    pub handles: u32,
}

#[repr(C)]
pub struct FdInfo {
    pub s_type: u32,
    pub next: *const c_void,
    pub object: Handle,
    pub kind: u32,
}

#[repr(C)]
pub struct SemaphoreInfo {
    pub s_type: u32,
    pub next: *const c_void,
    pub flags: u32,
}

#[repr(C)]
pub struct BufferBarrier {
    pub s_type: u32,
    pub next: *const c_void,
    pub source_access: u32,
    pub target_access: u32,
    pub source_family: u32,
    pub target_family: u32,
    pub buffer: Handle,
    pub offset: u64,
    pub size: u64,
}

#[repr(C)]
pub struct Identity {
    s_type: u32,
    next: *mut c_void,
    pub device: [u8; 16],
    pub driver: [u8; 16],
    luid: [u8; 8],
    node_mask: u32,
    valid_luid: u32,
}

#[repr(C)]
struct BufferInfo {
    s_type: u32,
    next: *const c_void,
    flags: u32,
    usage: u32,
    kind: u32,
}

#[repr(C)]
struct BufferProperties {
    s_type: u32,
    next: *mut c_void,
    features: u32,
    export_from_imported: u32,
    compatible: u32,
}

pub fn identity(physical: Handle) -> Identity {
    let mut identity = Identity {
        s_type: 1_000_071_004,
        ..unsafe { zeroed() }
    };
    let mut props = PhysicalDeviceProperties2 {
        s_type: 1_000_059_001,
        p_next: from_mut(&mut identity).cast(),
        ..unsafe { zeroed() }
    };
    unsafe { vkGetPhysicalDeviceProperties2(physical, &mut props) };
    identity
}

pub fn check_buffer(physical: Handle) -> Result<(), String> {
    let info = BufferInfo {
        s_type: 1_000_071_002,
        next: null(),
        flags: 0,
        usage: 2,
        kind: OPAQUE_FD,
    };
    let mut props = BufferProperties {
        s_type: 1_000_071_003,
        ..unsafe { zeroed() }
    };
    unsafe { vkGetPhysicalDeviceExternalBufferProperties(physical, &info, &mut props) };
    if props.features & 2 == 0 || props.compatible & OPAQUE_FD == 0 {
        return Err(
            "renderer.unsupported: Vulkan cannot export a full-precision Program buffer".into(),
        );
    }
    Ok(())
}

#[link(name = "vulkan")]
unsafe extern "C" {
    pub fn vkCreateSemaphore(
        device: Handle,
        info: *const SemaphoreInfo,
        allocator: *const c_void,
        semaphore: *mut Handle,
    ) -> i32;
    pub fn vkDestroySemaphore(device: Handle, semaphore: Handle, allocator: *const c_void);
    fn vkGetPhysicalDeviceExternalBufferProperties(
        physical: Handle,
        info: *const BufferInfo,
        properties: *mut BufferProperties,
    );
}
