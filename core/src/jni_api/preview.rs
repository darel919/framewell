//! Clip preview over JNI: open a clip from a file descriptor, attach a Surface, and present
//! one decoded frame at a position. Android only. Kotlin keeps the file descriptor open and
//! passes the Surface. Everything else happens in Rust.

use super::boundary::{envelope, guarded};
use super::registry::Registry;
use crate::media::decode::native::VideoDecoder;
use crate::media::decode::window::Surface;
use jni::JNIEnv;
use jni::objects::JObject;
use jni::sys::{jint, jlong, jstring};
use ndk_sys as ndk;
use serde_json::{Value, json};

static DECODERS: Registry<VideoDecoder> = Registry::new();
static WINDOWS: Registry<Surface> = Registry::new();

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_openClipFd(
    mut env: JNIEnv,
    _this: JObject,
    fd: jint,
    offset: jlong,
    length: jlong,
) -> jlong {
    guarded(&mut env, 0, |_| {
        let decoder = VideoDecoder::open(fd, offset, length).map_err(|e| e.to_string())?;
        Ok(DECODERS.insert(decoder))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_closeClip(
    _env: JNIEnv,
    _this: JObject,
    decoder: jlong,
) {
    DECODERS.remove(decoder);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_attachSurface(
    mut env: JNIEnv,
    _this: JObject,
    surface: JObject,
) -> jlong {
    guarded(&mut env, 0, |env| {
        let window = unsafe { ndk::ANativeWindow_fromSurface(env.get_raw(), surface.as_raw()) };
        let surface = unsafe { Surface::from_raw(window) }
            .ok_or_else(|| "the Surface is not valid".to_owned())?;
        Ok(WINDOWS.insert(surface))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_detachSurface(
    _env: JNIEnv,
    _this: JObject,
    window: jlong,
) {
    WINDOWS.remove(window);
}

/// Seeks the clip to `position_us`, decodes the frame there and presents it. Returns the
/// envelope `{"ok": true, "data": {width, height, presentationUs}}` or an error.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_presentClipFrame(
    mut env: JNIEnv,
    _this: JObject,
    decoder: jlong,
    window: jlong,
    position_us: jlong,
) -> jstring {
    let result = present(decoder, window, position_us);
    guarded(&mut env, std::ptr::null_mut(), |env| envelope(env, result))
}

fn present(decoder: jlong, window: jlong, position_us: jlong) -> Result<Value, String> {
    let frame = DECODERS.with(decoder, |clip| -> Result<_, String> {
        clip.seek_us(position_us).map_err(|e| e.to_string())?;
        let mut frame = clip.next_frame().map_err(|e| e.to_string())?;
        // Seeking lands on the sync sample before the target, so drop frames that come before it.
        while let Some(current) = frame.as_ref() {
            if current.presentation_us >= position_us {
                break;
            }
            frame = clip.next_frame().map_err(|e| e.to_string())?;
        }
        Ok(frame)
    })??;
    let frame = frame.ok_or_else(|| "the clip ended before that position".to_owned())?;
    WINDOWS.with(window, |surface| {
        surface
            .present(frame.width, frame.height, &frame.pixels)
            .map_err(|e| e.to_string())
    })??;
    Ok(json!({
        "width": frame.width,
        "height": frame.height,
        "presentationUs": frame.presentation_us,
    }))
}
