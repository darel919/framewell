use super::check;
use super::ffi::{self, AMediaExtractor, SEEK_PREVIOUS_SYNC};
use super::format::MediaFormat;

pub struct Extractor {
    raw: *mut AMediaExtractor,
}

unsafe impl Send for Extractor {}

impl Extractor {
    pub fn open(fd: i32, offset: i64, length: i64) -> Result<Self, String> {
        let raw = unsafe { ffi::extractor_new() };
        if raw.is_null() {
            return Err("Android could not create a media extractor".to_owned());
        }
        let extractor = Self { raw };
        let status = unsafe { ffi::extractor_set_data_source_fd(raw, fd, offset, length) };
        check(status, "open the media file")?;
        Ok(extractor)
    }

    pub fn track_count(&self) -> usize {
        unsafe { ffi::extractor_track_count(self.raw) }
    }

    pub fn track_format(&self, index: usize) -> Result<MediaFormat, String> {
        let raw = unsafe { ffi::extractor_track_format(self.raw, index) };
        MediaFormat::from_raw(raw, "track format")
    }

    pub fn select_track(&self, index: usize) -> Result<(), String> {
        let status = unsafe { ffi::extractor_select_track(self.raw, index) };
        check(status, "select a track")
    }

    pub fn seek_previous_sync(&self, position_us: i64) -> Result<(), String> {
        let status = unsafe { ffi::extractor_seek_to(self.raw, position_us, SEEK_PREVIOUS_SYNC) };
        check(status, "seek in the media file")
    }

    pub fn sample_time(&self) -> i64 {
        unsafe { ffi::extractor_sample_time(self.raw) }
    }

    pub fn advance(&self) -> bool {
        unsafe { ffi::extractor_advance(self.raw) }
    }

    pub fn read_sample(&self, buffer: &mut [u8]) -> isize {
        unsafe { ffi::extractor_read_sample_data(self.raw, buffer.as_mut_ptr(), buffer.len()) }
    }
}

impl Drop for Extractor {
    fn drop(&mut self) {
        unsafe { ffi::extractor_delete(self.raw) };
    }
}
