use super::boundary::{guarded, read_string};
use crate::monitor::{Event, Monitor, Program};
use crate::registry::Registry;
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{JNI_TRUE, jboolean, jlong, jstring};
use std::ptr::null_mut;

static MONITORS: Registry<Monitor> = Registry::new();

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_open(
    mut env: JNIEnv,
    _this: JObject,
    off: jboolean,
) -> jlong {
    guarded(&mut env, 0, |_| {
        Ok(MONITORS.insert(Monitor::new(off == JNI_TRUE)))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_update(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
    request: JString,
    program: jboolean,
) -> jstring {
    guarded(&mut env, null_mut(), |env| {
        let request = read_string(env, &request)?;
        let event = if program == JNI_TRUE {
            serde_json::from_str::<Program>(&request).map(Program::into_event)
        } else {
            serde_json::from_str::<Event>(&request)
        }
        .map_err(|error| error.to_string())?;
        let result = MONITORS
            .with(handle, |monitor| {
                serde_json::to_string(&monitor.apply(event))
            })?
            .map_err(|error| error.to_string())?;
        env.new_string(result)
            .map(JString::into_raw)
            .map_err(|error| error.to_string())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_close(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) {
    MONITORS.remove(handle);
}
