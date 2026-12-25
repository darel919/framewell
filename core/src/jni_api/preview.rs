//! Clip preview over JNI. Kotlin opens clips from file descriptors, attaches a Surface and
//! asks for a frame at a position. Decode, compositing and presentation all run in Rust, and
//! every frame goes through the renderer the project asks for. Android only.

use super::boundary::{envelope, guarded, read_string};
use super::registry::Registry;
use crate::media::decode::native::{Frame, VideoDecoder};
use crate::media::decode::window::Surface;
use crate::model::BlendMode;
use crate::render::backend::{BackendSession, Probe, Requested};
use crate::render::composite::Layer;
use jni::JNIEnv;
use jni::objects::{JIntArray, JLongArray, JObject, JString};
use jni::sys::{jint, jlong, jstring};
use ndk_sys as ndk;
use serde_json::{Value, json};

static DECODERS: Registry<VideoDecoder> = Registry::new();
static WINDOWS: Registry<Surface> = Registry::new();
/// A renderer session held by the registry. Its GL context is bound to a thread only while a
/// frame is drawn (`GpuCompositor::composite` binds it first), and the registry lock gives
/// one caller at a time, so moving the session between threads is safe.
struct SharedSession(BackendSession);

// SAFETY: see the type comment. Access is serialized by the registry's mutex.
unsafe impl Send for SharedSession {}

static COMPOSITORS: Registry<SharedSession> = Registry::new();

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

/// Opens the compositor for a project's renderer setting: "auto", "vulkan", "gles" or
/// "software". A renderer that cannot run stays in failure and reports why on present.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_openCompositor(
    mut env: JNIEnv,
    _this: JObject,
    renderer: JString,
) -> jlong {
    guarded(&mut env, 0, |env| {
        let name = read_string(env, &renderer)?;
        let requested: Requested = serde_json::from_value(Value::String(name.clone()))
            .map_err(|_| format!("unknown renderer {name}"))?;
        Ok(COMPOSITORS.insert(SharedSession(BackendSession::open(
            requested,
            &Probe::for_this_device(),
        ))))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_closeCompositor(
    _env: JNIEnv,
    _this: JObject,
    compositor: jlong,
) {
    COMPOSITORS.remove(compositor);
}

/// Seeks each clip to `position_us`, composites the clips bottom first with the blend codes
/// (0 normal, 1 add, 2 multiply, 3 screen, 4 overlay) and presents the result to the window.
/// Returns the envelope `{"ok": true, "data": {width, height, presentationUs}}` or an error.
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_presentClipStack(
    mut env: JNIEnv,
    _this: JObject,
    compositor: jlong,
    decoders: JLongArray,
    blends: JIntArray,
    position_us: jlong,
    window: jlong,
) -> jstring {
    let handles = read_longs(&mut env, &decoders);
    let codes = read_ints(&mut env, &blends);
    let result = match (handles, codes) {
        (Ok(handles), Ok(codes)) => {
            present_stack(compositor, &handles, &codes, position_us, window)
        }
        (Err(error), _) | (_, Err(error)) => Err(error),
    };
    guarded(&mut env, std::ptr::null_mut(), |env| envelope(env, result))
}

fn read_longs(env: &mut JNIEnv, array: &JLongArray) -> Result<Vec<i64>, String> {
    let length = env.get_array_length(array).map_err(|e| e.to_string())?;
    let mut out = vec![0i64; length as usize];
    env.get_long_array_region(array, 0, &mut out)
        .map_err(|e| e.to_string())?;
    Ok(out)
}

fn read_ints(env: &mut JNIEnv, array: &JIntArray) -> Result<Vec<i32>, String> {
    let length = env.get_array_length(array).map_err(|e| e.to_string())?;
    let mut out = vec![0i32; length as usize];
    env.get_int_array_region(array, 0, &mut out)
        .map_err(|e| e.to_string())?;
    Ok(out)
}

fn blend_from_code(code: i32) -> Result<BlendMode, String> {
    Ok(match code {
        0 => BlendMode::Normal,
        1 => BlendMode::Add,
        2 => BlendMode::Multiply,
        3 => BlendMode::Screen,
        4 => BlendMode::Overlay,
        other => return Err(format!("unknown blend code {other}")),
    })
}

fn present_stack(
    compositor: jlong,
    handles: &[i64],
    codes: &[i32],
    position_us: i64,
    window: jlong,
) -> Result<Value, String> {
    if handles.is_empty() || handles.len() != codes.len() {
        return Err("a stack needs one blend code per clip".to_owned());
    }
    let mut frames = Vec::with_capacity(handles.len());
    for &handle in handles {
        frames.push(frame_at(handle, position_us)?);
    }
    let (width, height) = (frames[0].width, frames[0].height);
    let mut layers = Vec::with_capacity(frames.len());
    for (frame, &code) in frames.iter().zip(codes) {
        if frame.width != width || frame.height != height {
            return Err(format!(
                "clip is {}x{}, the stack is {width}x{height}",
                frame.width, frame.height
            ));
        }
        layers.push(Layer {
            pixels: &frame.pixels,
            opacity: 1.0,
            blend: blend_from_code(code)?,
        });
    }
    let pixels = COMPOSITORS
        .with(compositor, |session| {
            session.0.composite(width, height, &layers)
        })?
        .map_err(|failure| failure.reason.clone())?;
    WINDOWS.with(window, |surface| {
        surface
            .present(width, height, &pixels)
            .map_err(|e| e.to_string())
    })??;
    Ok(json!({
        "width": width,
        "height": height,
        "presentationUs": frames[0].presentation_us,
    }))
}

/// Seeks a clip and returns the first frame at or after `position_us`.
fn frame_at(handle: i64, position_us: i64) -> Result<Frame, String> {
    DECODERS.with(handle, |clip| -> Result<Frame, String> {
        clip.seek_us(position_us).map_err(|e| e.to_string())?;
        loop {
            let frame = clip
                .next_frame()
                .map_err(|e| e.to_string())?
                .ok_or_else(|| "the clip ended before that position".to_owned())?;
            if frame.presentation_us >= position_us {
                return Ok(frame);
            }
        }
    })?
}
