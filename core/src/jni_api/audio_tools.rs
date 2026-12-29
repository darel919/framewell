use super::boundary::{envelope, guarded, new_floats, read_floats, read_string};
use crate::audio_tools::native;
use jni::JNIEnv;
use jni::objects::{JFloatArray, JObject, JString};
use jni::sys::{jfloatArray, jstring};

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_audio_analysis_AudioAnalysisNative_estimateSync(
    mut env: JNIEnv,
    _this: JObject,
    reference: JFloatArray,
    target: JFloatArray,
    request: JString,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let reference = read_floats(env, &reference)?;
        let target = read_floats(env, &target)?;
        let request = read_string(env, &request)?;
        envelope(env, native::estimate_sync(&request, reference, target))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_audio_analysis_AudioAnalysisNative_detectSilences(
    mut env: JNIEnv,
    _this: JObject,
    values: JFloatArray,
    request: JString,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let values = read_floats(env, &values)?;
        let request = read_string(env, &request)?;
        envelope(env, native::detect_silences(&request, values))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_audio_analysis_AudioAnalysisNative_sampleEnvelope(
    mut env: JNIEnv,
    _this: JObject,
    peaks: JFloatArray,
    request: JString,
) -> jfloatArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let peaks = read_floats(env, &peaks)?;
        let request = read_string(env, &request)?;
        let values = native::sample_envelope(&request, &peaks)?;
        new_floats(env, &values)
    })
}
