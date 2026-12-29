use crate::monitor::HdrTransfer;
use jni::objects::JObject;
use jni::sys::{JNIEnv, jobject};
use std::ffi::c_void;
use std::ptr::null_mut;

pub const BT709_LIMITED: i32 = 281_083_904;

#[repr(C)]
struct Buffer {
    width: i32,
    height: i32,
    stride: i32,
    format: i32,
    bits: *mut u32,
    reserved: [u32; 6],
}

#[link(name = "android")]
unsafe extern "C" {
    fn ANativeWindow_fromSurface(env: *mut JNIEnv, surface: jobject) -> *mut c_void;
    fn ANativeWindow_acquire(window: *mut c_void);
    fn ANativeWindow_release(window: *mut c_void);
    fn ANativeWindow_setBuffersGeometry(
        window: *mut c_void,
        width: i32,
        height: i32,
        format: i32,
    ) -> i32;
    fn ANativeWindow_getBuffersDataSpace(window: *mut c_void) -> i32;
    fn ANativeWindow_setBuffersDataSpace(window: *mut c_void, data_space: i32) -> i32;
    fn ANativeWindow_lock(window: *mut c_void, buffer: *mut Buffer, dirty: *mut c_void) -> i32;
    fn ANativeWindow_unlockAndPost(window: *mut c_void) -> i32;
}

pub struct Window(*mut c_void);

impl Window {
    pub fn open(env: &jni::JNIEnv, surface: &JObject) -> Result<Self, String> {
        let raw = unsafe { ANativeWindow_fromSurface(env.get_raw(), surface.as_raw()) };
        if raw.is_null() {
            return Err("renderer.missing: Missing Vulkan preview surface".into());
        }
        Ok(Self(raw))
    }

    pub fn encoder(native: *mut c_void) -> Result<Self, String> {
        if native.is_null() {
            return Err("renderer.missing: Missing encoder input surface".into());
        }
        Ok(Self(native))
    }

    pub(super) fn raw(&self) -> *mut c_void {
        self.0
    }

    pub(super) fn retain(&self) -> usize {
        unsafe { ANativeWindow_acquire(self.0) };
        self.0 as usize
    }

    pub(super) fn release_retained(window: usize) {
        unsafe { ANativeWindow_release(window as *mut c_void) };
    }

    pub fn resize(&self, size: (usize, usize)) -> Result<(), String> {
        if unsafe { ANativeWindow_setBuffersGeometry(self.0, size.0 as i32, size.1 as i32, 1) } != 0
        {
            return Err("renderer.failed: Could not size the Vulkan preview surface".into());
        }
        Ok(())
    }

    pub fn set_data_space(&self, data_space: i32) -> Result<(), String> {
        let set = unsafe { ANativeWindow_setBuffersDataSpace(self.0, data_space) };
        let confirmed = unsafe { ANativeWindow_getBuffersDataSpace(self.0) };
        if set != 0 || confirmed != data_space {
            return Err(
                "renderer.hdr: The encoder surface did not accept the requested colour dataspace"
                    .into(),
            );
        }
        Ok(())
    }

    pub fn confirm_hdr(&self, transfer: HdrTransfer) -> Result<(), String> {
        if unsafe { ANativeWindow_getBuffersDataSpace(self.0) } != transfer.dataspace() {
            return Err(
                "renderer.hdr: The Vulkan preview surface did not confirm the requested HDR dataspace".into(),
            );
        }
        Ok(())
    }

    pub fn present(&self, (w, h): (usize, usize), pixels: &[u32]) -> Result<(), String> {
        if w == 0 || h == 0 || w.checked_mul(h) != Some(pixels.len()) {
            return Err("renderer.invalid: Invalid Vulkan presentation size".into());
        }
        unsafe {
            let mut buffer = std::mem::zeroed();
            if ANativeWindow_lock(self.0, &mut buffer, null_mut()) != 0 {
                return Err("renderer.failed: Could not lock the Vulkan preview surface".into());
            }
            let valid = buffer.width == w as i32
                && buffer.height == h as i32
                && buffer.stride >= w as i32
                && buffer.format == 1
                && !buffer.bits.is_null();
            if valid {
                for (y, row) in pixels.chunks_exact(w).enumerate() {
                    let dst = buffer.bits.add(y * buffer.stride as usize);
                    std::ptr::copy_nonoverlapping(row.as_ptr(), dst, w);
                }
            }
            if ANativeWindow_unlockAndPost(self.0) != 0 || !valid {
                return Err("renderer.failed: Could not present the Vulkan preview".into());
            }
        }
        Ok(())
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        unsafe { ANativeWindow_release(self.0) };
    }
}
