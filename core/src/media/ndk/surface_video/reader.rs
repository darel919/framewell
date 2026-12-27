use super::super::{check, ffi::ANativeWindow};
use crate::diagnostics::resources::{Lease, SURFACES};
use std::ffi::c_void;
use std::os::fd::{AsRawFd, FromRawFd, IntoRawFd, OwnedFd};
use std::ptr::{NonNull, null_mut};
use std::rc::Rc;
use std::time::{Duration, Instant};

#[repr(C)]
#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub struct Crop {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
struct PollFd {
    fd: i32,
    events: i16,
    revents: i16,
}

#[link(name = "mediandk")]
unsafe extern "C" {
    fn AImageReader_newWithUsage(
        width: i32,
        height: i32,
        format: i32,
        usage: u64,
        max_images: i32,
        reader: *mut *mut c_void,
    ) -> i32;
    fn AImageReader_getWindow(reader: *mut c_void, window: *mut *mut ANativeWindow) -> i32;
    fn AImageReader_acquireNextImageAsync(
        reader: *mut c_void,
        image: *mut *mut c_void,
        fence: *mut i32,
    ) -> i32;
    fn AImageReader_delete(reader: *mut c_void);
    fn AImage_deleteAsync(image: *mut c_void, fence: i32);
    fn AImage_getHardwareBuffer(image: *const c_void, buffer: *mut *mut c_void) -> i32;
    fn AImage_getCropRect(image: *const c_void, crop: *mut Crop) -> i32;
    fn AImage_getTimestamp(image: *const c_void, timestamp_ns: *mut i64) -> i32;
}

unsafe extern "C" {
    fn poll(fds: *mut PollFd, count: u32, timeout_ms: i32) -> i32;
}

pub struct Reader {
    raw: NonNull<c_void>,
    _surface: Lease,
}

impl Reader {
    pub fn open(width: i32, height: i32) -> Result<Rc<Self>, String> {
        const PRIVATE: i32 = 0x22;
        const GPU_SAMPLED_IMAGE: u64 = 0x100;
        let mut reader = null_mut();
        check(
            unsafe {
                AImageReader_newWithUsage(width, height, PRIVATE, GPU_SAMPLED_IMAGE, 3, &mut reader)
            },
            "open a GPU image reader",
        )?;
        NonNull::new(reader)
            .map(|raw| {
                Rc::new(Self {
                    raw,
                    _surface: SURFACES.acquire(1),
                })
            })
            .ok_or_else(|| "Android returned no GPU image reader".into())
    }

    pub fn window(&self) -> Result<*mut ANativeWindow, String> {
        let mut window = null_mut();
        check(
            unsafe { AImageReader_getWindow(self.raw.as_ptr(), &mut window) },
            "get the GPU decoder surface",
        )?;
        NonNull::new(window)
            .map(NonNull::as_ptr)
            .ok_or_else(|| "Android returned no GPU decoder surface".into())
    }

    pub fn acquire(self: &Rc<Self>, deadline: Instant, timestamp_ns: i64) -> Result<Image, String> {
        let mut image = self.next(deadline)?;
        image.wait(deadline)?;
        let mut actual = 0;
        check(
            unsafe { AImage_getTimestamp(image.raw.as_ptr(), &mut actual) },
            "read the GPU image timestamp",
        )?;
        if actual != timestamp_ns {
            return Err("GPU image timestamp differs from the decoder output".into());
        }
        Ok(image)
    }

    fn next(self: &Rc<Self>, deadline: Instant) -> Result<Image, String> {
        const NO_BUFFER: i32 = -30_001;
        while Instant::now() < deadline {
            let mut raw = null_mut();
            let mut fd = -1;
            let status =
                unsafe { AImageReader_acquireNextImageAsync(self.raw.as_ptr(), &mut raw, &mut fd) };
            if status == NO_BUFFER {
                std::thread::sleep(Duration::from_millis(1));
                continue;
            }
            check(status, "acquire the GPU image")?;
            let fence = (fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd) });
            let raw = NonNull::new(raw).ok_or("Android returned no GPU image")?;
            return Ok(Image {
                raw,
                fence,
                _reader: Rc::clone(self),
            });
        }
        Err("Timed out acquiring the GPU image".into())
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        unsafe { AImageReader_delete(self.raw.as_ptr()) };
    }
}

pub struct Image {
    raw: NonNull<c_void>,
    fence: Option<OwnedFd>,
    _reader: Rc<Reader>,
}

impl Image {
    fn wait(&mut self, deadline: Instant) -> Result<(), String> {
        if let Some(fence) = &self.fence {
            let timeout = deadline
                .saturating_duration_since(Instant::now())
                .as_millis() as i32;
            let mut fd = PollFd {
                fd: fence.as_raw_fd(),
                events: 1,
                revents: 0,
            };
            if unsafe { poll(&mut fd, 1, timeout) } != 1 || fd.revents != 1 {
                return Err("GPU image acquire fence failed or timed out".into());
            }
            self.fence = None;
        }
        Ok(())
    }

    pub fn crop(&self) -> Result<Crop, String> {
        let mut crop = Crop::default();
        check(
            unsafe { AImage_getCropRect(self.raw.as_ptr(), &mut crop) },
            "read the GPU image crop",
        )?;
        Ok(crop)
    }

    pub fn buffer(&self) -> Result<NonNull<c_void>, String> {
        let mut buffer = null_mut();
        check(
            unsafe { AImage_getHardwareBuffer(self.raw.as_ptr(), &mut buffer) },
            "get the decoder hardware buffer",
        )?;
        NonNull::new(buffer).ok_or_else(|| "Android returned no decoder hardware buffer".into())
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        let fd = self.fence.take().map_or(-1, IntoRawFd::into_raw_fd);
        unsafe { AImage_deleteAsync(self.raw.as_ptr(), fd) };
    }
}
