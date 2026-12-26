use super::boundary::{guarded, read_ints, write_ints};
use crate::render::scope::analyze_argb;
use jni::JNIEnv;
use jni::objects::{JIntArray, JObject};
use jni::sys::{jint, jlong};

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_render_scopes_ScopeNative_analyze(
    mut env: JNIEnv,
    _this: JObject,
    argb: JIntArray,
    width: jint,
    height: jint,
    out: JIntArray,
) {
    guarded(&mut env, (), |env| {
        let pixels = read_ints(env, &argb)?;
        let scopes = analyze_argb(dimension(width)?, dimension(height)?, &pixels)
            .ok_or_else(|| "scope pixels do not match the frame size".to_owned())?;
        write_ints(env, &out, &scopes.to_flat())
    })
}

fn dimension(value: jint) -> Result<usize, String> {
    usize::try_from(value).map_err(|e| e.to_string())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_render_scopes_ScopeNative_analyzeHdrSource(
    mut env: JNIEnv,
    _this: JObject,
    fd: jint,
    offset: jlong,
    length: jlong,
    time_us: jlong,
    out: JIntArray,
) -> jint {
    guarded(&mut env, 0, |env| {
        let Some((format, scopes)) = hdr_source((fd, offset, length), time_us) else {
            return Ok(0);
        };
        write_ints(env, &out, &scopes.to_flat())?;
        Ok(format)
    })
}

#[cfg(target_os = "android")]
fn hdr_source(file: (i32, i64, i64), time_us: i64) -> Option<(jint, crate::render::scope::Scopes)> {
    use crate::color::hdr::Hdr;
    use crate::media::ndk::video::Decoder;
    use crate::render::scope::{BINS, analyze_bt2020_signal};

    let (mut decoder, hdr) = Decoder::open_hdr_scope(file, time_us).ok()??;
    let frame = decoder.scope_picture(time_us, BINS).ok()?;
    let format = match hdr {
        Hdr::Hlg => 1,
        Hdr::Pq => 2,
    };
    Some((format, analyze_bt2020_signal(&frame)))
}

#[cfg(not(target_os = "android"))]
fn hdr_source(
    _file: (i32, i64, i64),
    _time_us: i64,
) -> Option<(jint, crate::render::scope::Scopes)> {
    None
}
