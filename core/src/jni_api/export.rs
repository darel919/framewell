use super::boundary::{envelope, guarded, read_string};
use crate::export::output_integrity;
use jni::JNIEnv;
use jni::objects::{JLongArray, JObject, JString};
use jni::sys::{jlong, jstring};

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_export_ExportCore_firstOutputIssue(
    mut env: JNIEnv,
    _this: JObject,
    request: JString,
    video_us: JLongArray,
    audio_us: JLongArray,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let request = read_string(env, &request)?;
        let video = read_longs(env, &video_us)?;
        let audio = read_longs(env, &audio_us)?;
        envelope(env, output_integrity::check(&request, video, audio))
    })
}

fn read_longs(env: &mut JNIEnv, array: &JLongArray) -> Result<Vec<jlong>, String> {
    let length = env.get_array_length(array).map_err(|e| e.to_string())?;
    let mut values: Vec<jlong> = vec![0; length as usize];
    env.get_long_array_region(array, 0, &mut values)
        .map_err(|e| e.to_string())?;
    Ok(values)
}
