use super::boundary::{guarded, new_ints, read_ints, read_string};
use crate::model::{Project, Us};
use crate::render::software::preview::preview_frame;
use jni::JNIEnv;
use jni::objects::{JIntArray, JObject, JString};
use jni::sys::{jintArray, jlong};

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_softwareFrame(
    mut env: JNIEnv,
    _this: JObject,
    project_json: JString,
    time_us: jlong,
    source_pixels: JIntArray,
) -> jintArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let project_json = read_string(env, &project_json)?;
        let source_pixels = read_ints(env, &source_pixels)?;
        let frame = software_frame(&project_json, time_us, &source_pixels)?;
        new_ints(env, &frame)
    })
}

fn software_frame(
    project_json: &str,
    time_us: Us,
    source_pixels: &[i32],
) -> Result<Vec<i32>, String> {
    let project: Project = serde_json::from_str(project_json).map_err(|e| e.to_string())?;
    preview_frame(&project, time_us, source_pixels)
}
