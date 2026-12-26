use jni::objects::JObject;
use jni::sys::{JNIEnv, jobject};
use std::ffi::c_void;
use std::ptr::null_mut;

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
    fn ANativeWindow_release(window: *mut c_void);
    fn ANativeWindow_setBuffersGeometry(
        window: *mut c_void,
        width: i32,
        height: i32,
        format: i32,
    ) -> i32;
    fn ANativeWindow_lock(window: *mut c_void, buffer: *mut Buffer, dirty: *mut c_void) -> i32;
    fn ANativeWindow_unlockAndPost(window: *mut c_void) -> i32;
}

pub struct Window(*mut c_void);

impl Window {
    pub fn open(
        env: &jni::JNIEnv,
        surface: &JObject,
        size: (usize, usize),
    ) -> Result<Self, String> {
        let raw = unsafe { ANativeWindow_fromSurface(env.get_raw(), surface.as_raw()) };
        if raw.is_null() {
            return Err("Missing Vulkan preview surface".into());
        }
        let window = Self(raw);
        window.resize(size)?;
        Ok(window)
    }

    pub fn resize(&self, size: (usize, usize)) -> Result<(), String> {
        if unsafe { ANativeWindow_setBuffersGeometry(self.0, size.0 as i32, size.1 as i32, 1) } != 0
        {
            return Err("Could not size the Vulkan preview surface".into());
        }
        Ok(())
    }

    pub fn present(&self, (w, h): (usize, usize), pixels: &[u32]) -> Result<(), String> {
        if w == 0 || h == 0 || w.checked_mul(h) != Some(pixels.len()) {
            return Err("Invalid Vulkan presentation size".into());
        }
        unsafe {
            let mut buffer = std::mem::zeroed();
            if ANativeWindow_lock(self.0, &mut buffer, null_mut()) != 0 {
                return Err("Could not lock the Vulkan preview surface".into());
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
                return Err("Could not present the Vulkan preview".into());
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
