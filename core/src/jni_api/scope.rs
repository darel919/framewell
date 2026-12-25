use super::boundary::{guarded, read_ints, write_ints};
use crate::render::scope::analyze_argb;
use jni::JNIEnv;
use jni::objects::{JIntArray, JObject};
use jni::sys::jint;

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
