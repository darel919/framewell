use super::check;
use super::ffi::{self, AMediaCodec, AMediaCodecBufferInfo};
use super::format::MediaFormat;
use std::ffi::CString;

pub struct Codec {
    raw: *mut AMediaCodec,
    started: bool,
}

unsafe impl Send for Codec {}

pub enum Output {
    Pending,
    FormatChanged,
    Buffer {
        index: usize,
        info: AMediaCodecBufferInfo,
    },
}

impl Codec {
    pub fn decoder(mime: &str) -> Result<Self, String> {
        let type_name =
            CString::new(mime).map_err(|_| "The track's MIME type holds a NUL byte".to_owned())?;
        let raw = unsafe { ffi::codec_create_decoder(type_name.as_ptr()) };
        if raw.is_null() {
            return Err(format!("Android has no decoder for {mime}"));
        }
        Ok(Self {
            raw,
            started: false,
        })
    }

    pub fn configure(&mut self, format: &MediaFormat) -> Result<(), String> {
        self.configure_window(format, std::ptr::null_mut())
    }

    pub fn configure_window(
        &mut self,
        format: &MediaFormat,
        window: *mut ffi::ANativeWindow,
    ) -> Result<(), String> {
        let status = unsafe {
            ffi::codec_configure(self.raw, format.as_ptr(), window, std::ptr::null_mut(), 0)
        };
        check(status, "configure the decoder")
    }

    pub fn start(&mut self) -> Result<(), String> {
        check(unsafe { ffi::codec_start(self.raw) }, "start the codec")?;
        self.started = true;
        Ok(())
    }

    pub fn dequeue_input(&self, timeout_us: i64) -> Option<usize> {
        let index = unsafe { ffi::codec_dequeue_input(self.raw, timeout_us) };
        usize::try_from(index).ok()
    }

    pub fn with_input<R>(
        &self,
        index: usize,
        fill: impl FnOnce(&mut [u8]) -> R,
    ) -> Result<R, String> {
        let mut capacity = 0;
        let start = unsafe { ffi::codec_input_buffer(self.raw, index, &mut capacity) };
        if start.is_null() {
            return Err("Android returned no input buffer".to_owned());
        }
        let buffer = unsafe { std::slice::from_raw_parts_mut(start, capacity) };
        Ok(fill(buffer))
    }

    pub fn queue_input(
        &self,
        index: usize,
        size: usize,
        time_us: u64,
        flags: u32,
    ) -> Result<(), String> {
        let status = unsafe { ffi::codec_queue_input(self.raw, index, 0, size, time_us, flags) };
        check(status, "queue codec input")
    }

    pub fn dequeue_output(&self, timeout_us: i64) -> Output {
        let mut info = AMediaCodecBufferInfo {
            offset: 0,
            size: 0,
            presentation_time_us: 0,
            flags: 0,
        };
        let index = unsafe { ffi::codec_dequeue_output(self.raw, &mut info, timeout_us) };
        match usize::try_from(index) {
            Ok(index) => Output::Buffer { index, info },
            Err(_) if index == ffi::OUTPUT_FORMAT_CHANGED => Output::FormatChanged,
            Err(_) => Output::Pending,
        }
    }

    pub fn output_format(&self) -> Result<MediaFormat, String> {
        let raw = unsafe { ffi::codec_output_format(self.raw) };
        MediaFormat::from_raw(raw, "output format")
    }

    pub fn with_output<R>(
        &self,
        index: usize,
        offset: i32,
        size: i32,
        read: impl FnOnce(&[u8]) -> R,
    ) -> Result<R, String> {
        let mut capacity = 0;
        let start = unsafe { ffi::codec_output_buffer(self.raw, index, &mut capacity) };
        let range = usize::try_from(offset).ok().zip(usize::try_from(size).ok());
        match range {
            Some((offset, size)) if !start.is_null() && offset + size <= capacity => {
                let bytes = unsafe { std::slice::from_raw_parts(start.add(offset), size) };
                Ok(read(bytes))
            }
            _ => Err("Android returned an output buffer outside its bounds".to_owned()),
        }
    }

    pub fn flush(&self) -> Result<(), String> {
        check(
            unsafe { ffi::AMediaCodec_flush(self.raw) },
            "flush the decoder",
        )
    }

    pub fn render_output(&self, index: usize, timestamp_ns: i64) -> Result<(), String> {
        check(
            unsafe { ffi::AMediaCodec_releaseOutputBufferAtTime(self.raw, index, timestamp_ns) },
            "render a decoder buffer",
        )
    }

    pub fn release_output(&self, index: usize) -> Result<(), String> {
        let status = unsafe { ffi::codec_release_output(self.raw, index, false) };
        check(status, "release a codec buffer")
    }
}

impl Drop for Codec {
    fn drop(&mut self) {
        unsafe {
            if self.started {
                ffi::codec_stop(self.raw);
            }
            ffi::codec_delete(self.raw);
        }
    }
}

impl Codec {
    pub fn encoder(name: Option<&str>, format: &MediaFormat) -> Result<Self, String> {
        let raw = if let Some(name) = name {
            let name = CString::new(name).map_err(|e| e.to_string())?;
            unsafe { ffi::AMediaCodec_createCodecByName(name.as_ptr()) }
        } else {
            unsafe { ffi::AMediaCodec_createEncoderByType(c"audio/mp4a-latm".as_ptr()) }
        };
        if raw.is_null() {
            return Err("Android could not create the encoder".into());
        }
        let codec = Self {
            raw,
            started: false,
        };
        let status = unsafe {
            ffi::codec_configure(
                raw,
                format.as_ptr(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                1,
            )
        };
        check(status, "configure the encoder")?;
        Ok(codec)
    }

    pub fn name(&self) -> Result<String, String> {
        let mut name = std::ptr::null_mut();
        check(
            unsafe { ffi::AMediaCodec_getName(self.raw, &mut name) },
            "identify the encoder",
        )?;
        if name.is_null() {
            return Err("Missing encoder name".into());
        }
        let text = unsafe { std::ffi::CStr::from_ptr(name) }
            .to_string_lossy()
            .into_owned();
        unsafe { ffi::AMediaCodec_releaseName(self.raw, name) };
        Ok(text)
    }

    pub fn input_format(&self) -> Result<MediaFormat, String> {
        let raw = unsafe { ffi::AMediaCodec_getInputFormat(self.raw) };
        MediaFormat::from_raw(raw, "input format")
    }

    pub fn surface(&self) -> Result<*mut ffi::ANativeWindow, String> {
        let mut window = std::ptr::null_mut();
        let status = unsafe { ffi::AMediaCodec_createInputSurface(self.raw, &mut window) };
        check(status, "create the encoder input surface")?;
        Ok(window)
    }

    pub fn end_surface(&self) -> Result<(), String> {
        check(
            unsafe { ffi::AMediaCodec_signalEndOfInputStream(self.raw) },
            "finish surface input",
        )
    }
}
