//! Presents RGBA frames to an `ANativeWindow` (a Java Surface). The window must be in RGBA_8888
//! format, and frames are written row by row with the window's own stride.

use crate::render::blend::Rgba;
use ndk_sys as ndk;
use std::fmt;
use std::ptr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PresentError {
    Geometry(i32),
    Lock(i32),
    Post(i32),
    Size {
        frame: (usize, usize),
        window: (i32, i32),
    },
    Pixels {
        expected: usize,
        actual: usize,
    },
}

impl fmt::Display for PresentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Geometry(code) => write!(
                formatter,
                "the surface would not take RGBA_8888 (status {code})"
            ),
            Self::Lock(code) => {
                write!(formatter, "the surface could not be locked (status {code})")
            }
            Self::Post(code) => {
                write!(formatter, "the surface could not be posted (status {code})")
            }
            Self::Size { frame, window } => write!(
                formatter,
                "frame {}x{} does not fit the surface {}x{}",
                frame.0, frame.1, window.0, window.1
            ),
            Self::Pixels { expected, actual } => {
                write!(formatter, "frame has {actual} pixels, expected {expected}")
            }
        }
    }
}

impl std::error::Error for PresentError {}

/// An owned reference to a window. Dropping it releases the reference.
pub struct Surface {
    window: *mut ndk::ANativeWindow,
}

// The window is used from the thread that presents to it. The handle may move between threads.
unsafe impl Send for Surface {}

impl Surface {
    /// Takes over a window reference, such as one from `ANativeWindow_fromSurface`.
    ///
    /// # Safety
    /// `window` must be a valid `ANativeWindow` whose reference this value now owns.
    pub unsafe fn from_raw(window: *mut ndk::ANativeWindow) -> Option<Self> {
        (!window.is_null()).then_some(Self { window })
    }

    /// Writes one frame and posts it to the display.
    pub fn present(
        &mut self,
        width: usize,
        height: usize,
        pixels: &[Rgba],
    ) -> Result<(), PresentError> {
        if pixels.len() != width * height {
            return Err(PresentError::Pixels {
                expected: width * height,
                actual: pixels.len(),
            });
        }
        let (w, h) = (width as i32, height as i32);
        let geometry = unsafe {
            ndk::ANativeWindow_setBuffersGeometry(
                self.window,
                w,
                h,
                ndk::ANativeWindow_LegacyFormat::WINDOW_FORMAT_RGBA_8888.0 as i32,
            )
        };
        if geometry != 0 {
            return Err(PresentError::Geometry(geometry));
        }
        let mut buffer = ndk::ANativeWindow_Buffer {
            width: 0,
            height: 0,
            stride: 0,
            format: 0,
            bits: ptr::null_mut(),
            reserved: [0; 6],
        };
        let lock = unsafe { ndk::ANativeWindow_lock(self.window, &mut buffer, ptr::null_mut()) };
        if lock != 0 {
            return Err(PresentError::Lock(lock));
        }
        if buffer.width < w || buffer.height < h || buffer.bits.is_null() {
            unsafe { ndk::ANativeWindow_unlockAndPost(self.window) };
            return Err(PresentError::Size {
                frame: (width, height),
                window: (buffer.width, buffer.height),
            });
        }
        let bits = buffer.bits.cast::<u8>();
        let row_bytes = width * 4;
        for row in 0..height {
            let dest = unsafe { bits.add(row * buffer.stride as usize * 4) };
            let out = unsafe { std::slice::from_raw_parts_mut(dest, row_bytes) };
            for (col, pixel) in pixels[row * width..(row + 1) * width].iter().enumerate() {
                for (channel, value) in pixel.iter().enumerate() {
                    out[col * 4 + channel] = (value.clamp(0.0, 1.0) * 255.0).round() as u8;
                }
            }
        }
        let post = unsafe { ndk::ANativeWindow_unlockAndPost(self.window) };
        if post != 0 {
            return Err(PresentError::Post(post));
        }
        Ok(())
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe { ndk::ANativeWindow_release(self.window) };
    }
}
