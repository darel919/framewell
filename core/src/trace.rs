#[cfg(target_os = "android")]
pub fn hardware_decode() {
    write("decode-input=hardware-buffer");
}

#[cfg(target_os = "android")]
pub fn decode_fallback(reason: &str) {
    write(&format!("decode-input=cpu-copy reason={reason}"));
}

#[cfg(target_os = "android")]
pub fn present_fallback(reason: &str) {
    write(&format!("presentation=cpu-copy reason={reason}"));
}

#[cfg(target_os = "android")]
pub fn hdr_window_fallback(reason: &str) {
    write(&format!("presentation=sdr-window reason={reason}"));
}

pub fn cpu_copy(stage: &str, source: &str, bytes: usize) {
    write(&format!(
        "cpu-copy stage={stage} source={source} bytes={bytes}"
    ));
}

pub fn gpu_pass(stage: &str, shader: impl std::fmt::Debug) {
    write(&format!("gpu-pass stage={stage} shader={shader:?}"));
}

#[cfg(target_os = "android")]
fn write(line: &str) {
    use std::ffi::{CString, c_char, c_int};

    const INFO: c_int = 4;

    #[link(name = "log")]
    unsafe extern "C" {
        fn __android_log_write(priority: c_int, tag: *const c_char, text: *const c_char) -> c_int;
    }

    if let Ok(text) = CString::new(line) {
        unsafe { __android_log_write(INFO, c"FramewellTrace".as_ptr(), text.as_ptr()) };
    }
}

#[cfg(not(target_os = "android"))]
fn write(_line: &str) {}
