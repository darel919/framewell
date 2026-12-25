mod audio;
mod audio_tools;
mod boundary;
mod color;
mod device;
mod export;
#[cfg(target_os = "android")]
mod preview;
mod recovery;
mod reference;
mod registry;
pub mod session;
mod stateless;
mod subtitle;

use boundary::{envelope, guarded, read_string};
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{jlong, jstring};
use registry::Registry;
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
