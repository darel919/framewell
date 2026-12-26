use super::boundary::guarded;
use crate::registry::Registry;
use crate::render::sources::Sources;
use jni::JNIEnv;
use jni::objects::JObject;
use jni::sys::jlong;

pub static SOURCES: Registry<Sources> = Registry::new();

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_openSources(
    mut env: JNIEnv,
    _this: JObject,
) -> jlong {
    guarded(&mut env, 0, |_| Ok(SOURCES.insert(Sources::default())))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_releaseSources(
    _env: JNIEnv,
    _this: JObject,
    sources: jlong,
) {
    SOURCES.with(sources, Sources::release).ok();
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_closeSources(
    _env: JNIEnv,
    _this: JObject,
    sources: jlong,
) {
    SOURCES.remove(sources);
}
