use super::check;
use super::ffi::{self, AMediaExtractor, SEEK_PREVIOUS_SYNC};
use super::format::{Key, MediaFormat};
use crate::export::matroska;
use std::path::Path;

pub struct Extractor {
    raw: *mut AMediaExtractor,
    source: (i32, i64, i64),
}

unsafe impl Send for Extractor {}

impl Extractor {
    pub fn open(fd: i32, offset: i64, length: i64) -> Result<Self, String> {
        let raw = unsafe { ffi::extractor_new() };
        if raw.is_null() {
            return Err("Android could not create a media extractor".to_owned());
        }
        let extractor = Self {
            raw,
            source: (fd, offset, length),
        };
        let status = unsafe { ffi::extractor_set_data_source_fd(raw, fd, offset, length) };
        check(status, "open the media file")?;
        Ok(extractor)
    }

    pub fn track_count(&self) -> usize {
        unsafe { ffi::extractor_track_count(self.raw) }
    }

    pub fn track_format(&self, index: usize) -> Result<MediaFormat, String> {
        if index >= self.track_count() {
            return Err("The selected media track is no longer available".to_owned());
        }
        let raw = unsafe { ffi::extractor_track_format(self.raw, index) };
        let mut format = MediaFormat::from_raw(raw, "track format")?;
        self.apply_container_rotation(&mut format);
        Ok(format)
    }

    fn apply_container_rotation(&self, format: &mut MediaFormat) {
        if format.get_i32(Key::Rotation).is_some() {
            return;
        }
        let Some(mime) = format
            .get_string(Key::Mime)
            .filter(|mime| mime.starts_with("video/"))
        else {
            return;
        };
        if let Some(rotation) = self.container_rotation(&mime) {
            format.set_i32(Key::Rotation, rotation);
        }
    }

    fn container_rotation(&self, mime: &str) -> Option<i32> {
        let (fd, offset, length) = self.source;
        let start = u64::try_from(offset).ok()?;
        let length = u64::try_from(length).ok();
        let path = format!("/proc/self/fd/{fd}");
        let description = matroska::probe(Path::new(&path), start, length, None, mime)?;
        description.display_rotation.map(i32::from)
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

impl Extractor {
    pub fn select(&self, prefix: &str) -> Result<MediaFormat, String> {
        for index in 0..self.track_count() {
            let format = self.track_format(index)?;
            if format
                .get_string(super::format::Key::Mime)
                .is_some_and(|mime| mime.starts_with(prefix))
            {
                self.select_track(index)?;
                return Ok(format);
            }
        }
        Err(format!("No {prefix} track in the source"))
    }

    pub fn select_video(&self, index: usize) -> Result<MediaFormat, String> {
        let format = self.track_format(index)?;
        if !format
            .get_string(Key::Mime)
            .is_some_and(|mime| mime.starts_with("video/"))
        {
            return Err("The selected source track is not a video track".to_owned());
        }
        self.select_track(index)?;
        Ok(format)
    }

    pub fn sample_flags(&self) -> u32 {
        unsafe { ffi::AMediaExtractor_getSampleFlags(self.raw) }
    }

    pub fn sample_size(&self) -> Result<usize, String> {
        usize::try_from(unsafe { ffi::AMediaExtractor_getSampleSize(self.raw) })
            .map_err(|_| "Missing encoded sample".into())
    }
}
