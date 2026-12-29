use super::ffi::{self, AMediaFormat};
use std::ffi::{CStr, c_char};

#[derive(Clone, Copy)]
pub enum Key {
    Width,
    Height,
    Mime,
    DurationUs,
    SampleRate,
    ChannelCount,
    PcmEncoding,
    Profile,
    ColorStandard,
    ColorTransfer,
    ColorRange,
    Rotation,
}

impl Key {
    fn name(self) -> *const c_char {
        unsafe {
            match self {
                Self::Width => ffi::KEY_WIDTH,
                Self::Height => ffi::KEY_HEIGHT,
                Self::Mime => ffi::KEY_MIME,
                Self::DurationUs => ffi::KEY_DURATION,
                Self::SampleRate => ffi::KEY_SAMPLE_RATE,
                Self::ChannelCount => ffi::KEY_CHANNEL_COUNT,
                Self::PcmEncoding => ffi::KEY_PCM_ENCODING,
                Self::Profile => ffi::KEY_PROFILE,
                Self::ColorStandard => ffi::KEY_COLOR_STANDARD,
                Self::ColorTransfer => ffi::KEY_COLOR_TRANSFER,
                Self::ColorRange => ffi::KEY_COLOR_RANGE,
                Self::Rotation => ffi::KEY_ROTATION,
            }
        }
    }
}

pub struct MediaFormat {
    raw: *mut AMediaFormat,
}

unsafe impl Send for MediaFormat {}

impl MediaFormat {
    pub fn from_raw(raw: *mut AMediaFormat, what: &str) -> Result<Self, String> {
        if raw.is_null() {
            Err(format!("Android returned no {what}"))
        } else {
            Ok(Self { raw })
        }
    }

    pub fn as_ptr(&self) -> *const AMediaFormat {
        self.raw.cast_const()
    }

    pub fn get_i32(&self, key: Key) -> Option<i32> {
        let mut value = 0;
        let found = unsafe { ffi::format_get_i32(self.raw, key.name(), &mut value) };
        found.then_some(value)
    }

    pub fn get_i64(&self, key: Key) -> Option<i64> {
        let mut value = 0;
        let found = unsafe { ffi::format_get_i64(self.raw, key.name(), &mut value) };
        found.then_some(value)
    }

    pub fn get_string(&self, key: Key) -> Option<String> {
        let mut text: *const c_char = std::ptr::null();
        let found = unsafe { ffi::format_get_string(self.raw, key.name(), &mut text) };
        if !found || text.is_null() {
            return None;
        }
        Some(
            unsafe { CStr::from_ptr(text) }
                .to_string_lossy()
                .into_owned(),
        )
    }

    pub fn set_i32(&mut self, key: Key, value: i32) {
        unsafe { ffi::format_set_i32(self.raw, key.name(), value) }
    }
}

impl Drop for MediaFormat {
    fn drop(&mut self) {
        unsafe { ffi::format_delete(self.raw) };
    }
}

impl MediaFormat {
    pub fn new(mime: &str) -> Result<Self, String> {
        let mime = std::ffi::CString::new(mime).map_err(|e| e.to_string())?;
        let format = Self::from_raw(unsafe { ffi::AMediaFormat_new() }, "encoder format")?;
        unsafe { ffi::AMediaFormat_setString(format.raw, ffi::KEY_MIME, mime.as_ptr()) };
        Ok(format)
    }

    pub fn integer(&self, key: &CStr) -> Option<i32> {
        let mut value = 0;
        unsafe { ffi::format_get_i32(self.raw, key.as_ptr(), &mut value) }.then_some(value)
    }

    pub fn set(&mut self, key: &CStr, value: i32) {
        unsafe { ffi::format_set_i32(self.raw, key.as_ptr(), value) }
    }

    pub fn set_float(&mut self, key: &CStr, value: f32) {
        unsafe { ffi::AMediaFormat_setFloat(self.raw, key.as_ptr(), value) }
    }
}

impl MediaFormat {
    pub fn config(&self, key: &CStr) -> Vec<u8> {
        let mut buffer = std::ptr::null_mut();
        let mut size = 0;
        let found =
            unsafe { ffi::AMediaFormat_getBuffer(self.raw, key.as_ptr(), &mut buffer, &mut size) };
        if !found || buffer.is_null() {
            return Vec::new();
        }
        unsafe { std::slice::from_raw_parts(buffer, size) }.to_vec()
    }

    pub fn crop(&self, width: i32, height: i32) -> [i32; 4] {
        let (mut left, mut top, mut right, mut bottom) = (0, 0, 0, 0);
        let found = unsafe {
            ffi::AMediaFormat_getRect(
                self.raw,
                c"crop".as_ptr(),
                &mut left,
                &mut top,
                &mut right,
                &mut bottom,
            )
        };
        if found {
            [left, top, right, bottom]
        } else {
            [
                self.integer(c"crop-left").unwrap_or(0),
                self.integer(c"crop-top").unwrap_or(0),
                self.integer(c"crop-right").unwrap_or(width - 1),
                self.integer(c"crop-bottom").unwrap_or(height - 1),
            ]
        }
    }
}
