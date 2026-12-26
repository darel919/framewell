use super::boundary::{guarded, new_longs, read_string};
use super::origin::open_file;
use crate::model::Project;
use crate::playback::transport::{State, Transport};
use crate::registry::Registry;
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{jfloat, jlong, jlongArray, jstring};

static TRANSPORTS: Registry<Transport> = Registry::new();

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_openAudioTransport(
    mut env: JNIEnv,
    _this: JObject,
    project_json: JString,
    origin: JObject,
) -> jlong {
    guarded(&mut env, 0, |env| {
        let json = read_string(env, &project_json)?;
        let project: Project = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        let transport = Transport::open(project, &mut |uri| open_file(env, &origin, uri))?;
        Ok(TRANSPORTS.insert(transport))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_playAudioTransport(
    mut env: JNIEnv,
    _this: JObject,
    transport: jlong,
) {
    guarded(&mut env, (), |_| {
        TRANSPORTS.with(transport, Transport::play)?
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_pauseAudioTransport(
    mut env: JNIEnv,
    _this: JObject,
    transport: jlong,
) {
    guarded(&mut env, (), |_| {
        TRANSPORTS.with(transport, Transport::pause)
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_seekAudioTransport(
    mut env: JNIEnv,
    _this: JObject,
    transport: jlong,
    position_us: jlong,
) {
    guarded(&mut env, (), |_| {
        TRANSPORTS.with(transport, |held| held.seek(position_us))?
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_volumeAudioTransport(
    mut env: JNIEnv,
    _this: JObject,
    transport: jlong,
    volume: jfloat,
) {
    guarded(&mut env, (), |_| {
        TRANSPORTS.with(transport, |held| held.set_volume(volume))
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_statusAudioTransport(
    mut env: JNIEnv,
    _this: JObject,
    transport: jlong,
) -> jlongArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let status = TRANSPORTS.with(transport, Transport::status)?;
        let state = match status.state {
            State::Paused => 0,
            State::Playing => 1,
            State::Failed => 2,
            State::Ended => 3,
        };
        new_longs(env, &[state, status.position_us])
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_errorAudioTransport(
    mut env: JNIEnv,
    _this: JObject,
    transport: jlong,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let error = TRANSPORTS.with(transport, |held| {
            held.error().unwrap_or_default().to_owned()
        })?;
        env.new_string(error)
            .map(|text| text.into_raw())
            .map_err(|e| e.to_string())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_closeAudioTransport(
    _env: JNIEnv,
    _this: JObject,
    transport: jlong,
) {
    TRANSPORTS.remove(transport);
}
