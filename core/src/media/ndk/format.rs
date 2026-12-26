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
