use super::boundary::{guarded, new_floats, new_longs, read_floats, read_string};
use super::registry::Registry;
use crate::audio::{EffectChain, detect_beats, envelope_db, integrated_lufs, waveform_peaks};
use jni::JNIEnv;
use jni::objects::{JFloatArray, JObject, JString};
use jni::sys::{jfloat, jfloatArray, jint, jlong, jlongArray};

static CHAINS: Registry<EffectChain> = Registry::new();

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_createAudioChain(
    mut env: JNIEnv,
    _this: JObject,
    effects: JString,
    sample_rate: jint,
) -> jlong {
    guarded(&mut env, 0, |env| {
        let effects: Vec<_> =
            serde_json::from_str(&read_string(env, &effects)?).map_err(|e| e.to_string())?;
        Ok(CHAINS.insert(EffectChain::new(&effects, sample_rate.max(1) as u32)))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_processAudio(
    mut env: JNIEnv,
    _this: JObject,
    chain: jlong,
    samples: JFloatArray,
    length: jint,
) {
    guarded(&mut env, (), |env| {
        let mut buffer = read_floats(env, &samples)?;
        let used = (length.max(0) as usize).min(buffer.len());
        CHAINS.with(chain, |c| c.process(&mut buffer[..used]))?;
        env.set_float_array_region(&samples, 0, &buffer[..used])
            .map_err(|e| e.to_string())
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_audioChainLatency(
    mut env: JNIEnv,
    _this: JObject,
    chain: jlong,
) -> jint {
    guarded(&mut env, 0, |_| {
        let mut frames = 0;
        CHAINS.with(chain, |c| frames = c.latency_frames())?;
        Ok(jint::try_from(frames).unwrap_or(jint::MAX))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_destroyAudioChain(
    _env: JNIEnv,
    _this: JObject,
    chain: jlong,
) {
    CHAINS.remove(chain);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_envelopeDb(
    mut env: JNIEnv,
    _this: JObject,
    samples: JFloatArray,
    sample_rate: jint,
    window_ms: jint,
) -> jfloatArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let samples = read_floats(env, &samples)?;
        new_floats(
            env,
            &envelope_db(&samples, sample_rate.max(1) as u32, window_ms.max(1) as u32),
        )
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_detectBeats(
    mut env: JNIEnv,
    _this: JObject,
    samples: JFloatArray,
    sample_rate: jint,
) -> jlongArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let samples = read_floats(env, &samples)?;
        new_longs(env, &detect_beats(&samples, sample_rate.max(1) as u32))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_integratedLufs(
    mut env: JNIEnv,
    _this: JObject,
    samples: JFloatArray,
    sample_rate: jint,
) -> jfloat {
    guarded(&mut env, f32::NEG_INFINITY, |env| {
        let samples = read_floats(env, &samples)?;
        Ok(integrated_lufs(&samples, sample_rate.max(1) as u32))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_waveformPeaks(
    mut env: JNIEnv,
    _this: JObject,
    samples: JFloatArray,
    frames_per_peak: jint,
) -> jfloatArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let samples = read_floats(env, &samples)?;
        new_floats(
            env,
            &waveform_peaks(&samples, frames_per_peak.max(1) as usize),
        )
    })
}
