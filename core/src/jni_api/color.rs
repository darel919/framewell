use super::boundary::{envelope, guarded, read_string};
use crate::color::autocorrect::{Basis, analyze_from};
use jni::JNIEnv;
use jni::objects::{JIntArray, JObject, JObjectArray, JString};
use jni::sys::jstring;
use serde_json::json;

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_color_autocorrect_AutoColorNative_analyze(
    mut env: JNIEnv,
    _this: JObject,
    frames: JObjectArray,
    basis: JString,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let frames = read_frames(env, &frames)?;
        let basis: Basis =
            serde_json::from_str(&read_string(env, &basis)?).map_err(|error| error.to_string())?;
        envelope(
            env,
            analyze_from(basis, &frames).map(|outcome| json!(outcome)),
        )
    })
}

fn read_frames(env: &mut JNIEnv, frames: &JObjectArray) -> Result<Vec<Vec<u32>>, String> {
    let count = env.get_array_length(frames).map_err(|e| e.to_string())?;
    let mut decoded = Vec::with_capacity(count as usize);
    for index in 0..count {
        let frame = env
            .get_object_array_element(frames, index)
            .map_err(|e| e.to_string())?;
        decoded.push(read_pixels(env, &JIntArray::from(frame))?);
    }
    Ok(decoded)
}

fn read_pixels(env: &mut JNIEnv, pixels: &JIntArray) -> Result<Vec<u32>, String> {
    let length = env.get_array_length(pixels).map_err(|e| e.to_string())?;
    let mut values = vec![0; length as usize];
    env.get_int_array_region(pixels, 0, &mut values)
        .map_err(|e| e.to_string())?;
    Ok(values.into_iter().map(|value| value as u32).collect())
}
