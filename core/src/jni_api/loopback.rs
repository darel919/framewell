use super::boundary::guarded;
use crate::audio::loopback;
use jni::JNIEnv;
use jni::objects::{JObject, JShortArray};
use jni::sys::{jint, jlong, jshortArray};

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_device_recording_LoopbackNative_captureFrames(
    _env: JNIEnv,
    _this: JObject,
) -> jint {
    loopback::CAPTURE_FRAMES as jint
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_device_recording_LoopbackNative_prerollFrames(
    _env: JNIEnv,
    _this: JObject,
) -> jint {
    loopback::PREROLL_FRAMES as jint
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_device_recording_LoopbackNative_signal(
    mut env: JNIEnv,
    _this: JObject,
) -> jshortArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let mut signal = loopback::probe();
        signal.resize(loopback::CAPTURE_FRAMES, 0);
        let array = env
            .new_short_array(signal.len() as jint)
            .map_err(|e| e.to_string())?;
        env.set_short_array_region(&array, 0, &signal)
            .map_err(|e| e.to_string())?;
        Ok(array.into_raw())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_device_recording_LoopbackNative_measure(
    mut env: JNIEnv,
    _this: JObject,
    pcm: JShortArray,
    cue_nanos: jlong,
    timestamp_nanos: jlong,
    timestamp_frame: jlong,
) -> jlong {
    guarded(&mut env, -1, |env| {
        let length = env.get_array_length(&pcm).map_err(|e| e.to_string())? as usize;
        if length != loopback::CAPTURE_FRAMES {
            return Ok(-1);
        }
        let mut samples = vec![0; length];
        env.get_short_array_region(&pcm, 0, &mut samples)
            .map_err(|e| e.to_string())?;
        Ok(
            loopback::measure_us(&samples, cue_nanos, timestamp_nanos, timestamp_frame)
                .unwrap_or(-1),
        )
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_device_recording_LoopbackNative_captureOffset(
    _env: JNIEnv,
    _this: JObject,
    measured_us: jlong,
    cue_nanos: jlong,
    timestamp_nanos: jlong,
    timestamp_frame: jlong,
) -> jlong {
    loopback::capture_offset_us(measured_us, cue_nanos, timestamp_nanos, timestamp_frame)
        .unwrap_or(i64::MIN)
}
