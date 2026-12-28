mod audio;
mod audio_tools;
mod boundary;
mod color;
mod device;
mod export;
#[cfg(target_os = "android")]
mod export_images;
#[cfg(target_os = "android")]
mod export_media;
#[cfg(target_os = "android")]
mod gles;
mod grain_frame;
mod loopback;
#[cfg(target_os = "android")]
mod matting;
mod media;
#[cfg(target_os = "android")]
mod monitor;
mod origin;
#[cfg(target_os = "android")]
mod proxy;
mod recovery;
mod reference;
mod scope;
pub mod session;
mod software;
#[cfg(target_os = "android")]
mod software_frames;
mod sources;
mod stateless;
mod subtitle;
mod transport;

use crate::registry::Registry;
use boundary::{envelope, guarded, read_string};
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{jlong, jstring};
use session::Session;
use std::path::PathBuf;

static SESSIONS: Registry<Session> = Registry::new();

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_openSession(
    mut env: JNIEnv,
    _this: JObject,
    directory: JString,
    default_name: JString,
) -> jlong {
    guarded(&mut env, 0, |env| {
        let directory = PathBuf::from(read_string(env, &directory)?);
        let name = read_string(env, &default_name)?;
        Ok(SESSIONS.insert(Session::open(&directory, &name)?))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_dispatch(
    mut env: JNIEnv,
    _this: JObject,
    session: jlong,
    request: JString,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let request = read_string(env, &request)?;
        let result = SESSIONS
            .with(session, |s| s.dispatch(&request))
            .and_then(|r| r);
        envelope(env, result)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_closeSession(
    _env: JNIEnv,
    _this: JObject,
    session: jlong,
) {
    SESSIONS.remove(session);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_call(
    mut env: JNIEnv,
    _this: JObject,
    request: JString,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let request = read_string(env, &request)?;
        envelope(env, stateless::call(&request))
    })
}
