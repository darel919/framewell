use super::boundary::{guarded, read_string};
use crate::monitor::identity::FrameId;
use crate::monitor::queue::{Queue, Stamp};
use crate::monitor::{Event, Monitor, Program};
use crate::registry::Registry;
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{JNI_TRUE, jboolean, jlong, jstring};
use serde::Serialize;
use std::ptr::null_mut;

static MONITORS: Registry<Monitor> = Registry::new();
static FRAME_QUEUES: Registry<Queue> = Registry::new();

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
        let result = MONITORS.with(handle, |monitor| {
            apply_request(monitor, &request, program == JNI_TRUE)
        })??;
        env.new_string(result)
            .map(JString::into_raw)
            .map_err(|error| error.to_string())
    })
}

fn apply_request(monitor: &mut Monitor, request: &str, program: bool) -> Result<String, String> {
    let snapshot = if program {
        let program = serde_json::from_str::<Program>(request).map_err(|e| e.to_string())?;
        monitor.apply_program(program)
    } else {
        let event = serde_json::from_str::<Event>(request).map_err(|e| e.to_string())?;
        monitor.apply(event)
    };
    serde_json::to_string(&snapshot).map_err(|e| e.to_string())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_close(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) {
    MONITORS.remove(handle);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_openFrameQueue(
    mut env: JNIEnv,
    _this: JObject,
) -> jlong {
    guarded(&mut env, 0, |_| Ok(FRAME_QUEUES.insert(Queue::default())))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_submitFrame(
    mut env: JNIEnv,
    _this: JObject,
    queue: jlong,
    revision: jlong,
    pts_us: jlong,
    render: jlong,
    plan_hash: jlong,
) -> jstring {
    guarded(&mut env, null_mut(), |env| {
        let id = FrameId {
            revision: revision as u64,
            pts_us,
            render: render as u64,
            plan_hash: plan_hash as u64,
        };
        let admission = FRAME_QUEUES.with(queue, |frames| frames.submit(id))?;
        reply(env, &admission)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_acknowledgeFrame(
    mut env: JNIEnv,
    _this: JObject,
    queue: jlong,
    generation: jlong,
    serial: jlong,
    delivered: jboolean,
) -> jstring {
    guarded(&mut env, null_mut(), |env| {
        let stamp = Stamp {
            generation: generation as u64,
            serial: serial as u64,
        };
        let release = FRAME_QUEUES.with(queue, |frames| {
            frames.acknowledge(stamp, delivered == JNI_TRUE)
        })?;
        reply(env, &release)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_resetFrames(
    mut env: JNIEnv,
    _this: JObject,
    queue: jlong,
) {
    guarded(&mut env, (), |_| FRAME_QUEUES.with(queue, Queue::reset));
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_countDroppedFrame(
    mut env: JNIEnv,
    _this: JObject,
    queue: jlong,
) {
    guarded(&mut env, (), |_| {
        FRAME_QUEUES.with(queue, Queue::count_dropped)
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_closeFrameQueue(
    _env: JNIEnv,
    _this: JObject,
    queue: jlong,
) {
    FRAME_QUEUES.remove(queue);
}

fn reply<T: Serialize>(env: &mut JNIEnv, value: &T) -> Result<jstring, String> {
    let text = serde_json::to_string(value).map_err(|error| error.to_string())?;
    env.new_string(text)
        .map(JString::into_raw)
        .map_err(|error| error.to_string())
}
