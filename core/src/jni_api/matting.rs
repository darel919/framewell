use super::boundary::{envelope, guarded, new_floats, new_longs, read_floats, read_string};
use super::origin::FileOrigin;
use crate::diagnostics::outputs_agree;
use crate::matting::{self, MODEL_SIDE, Writer};
use crate::model::Media;
use crate::registry::Registry;
use crate::render::software::plan::need;
use crate::render::sources::Sources;
use jni::JNIEnv;
use jni::objects::{JFloatArray, JObject, JString};
use jni::sys::{JNI_FALSE, JNI_TRUE, jboolean, jfloatArray, jlong, jlongArray, jstring};
use serde_json::json;
use std::path::Path;

struct Job {
    writer: Writer,
    media: Media,
    sources: Sources,
}

static JOBS: Registry<Job> = Registry::new();

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_configureMatting(
    mut env: JNIEnv,
    _this: JObject,
    directory: JString,
) {
    guarded(&mut env, (), |env| {
        matting::configure(Path::new(&read_string(env, &directory)?))
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_openMatting(
    mut env: JNIEnv,
    _this: JObject,
    media_json: JString,
) -> jlongArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let media: Media = serde_json::from_str(&read_string(env, &media_json)?)
            .map_err(|error| error.to_string())?;
        let count = matting::sample_count(&media)?;
        let writer = Writer::start(&media, count)?;
        let handle = JOBS.insert(Job {
            writer,
            media,
            sources: Sources::default(),
        });
        let result = new_longs(env, &[handle, count as i64]);
        if result.is_err() {
            JOBS.remove(handle);
        }
        result
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_mattingInput(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
    origin: JObject,
    route: JString,
) -> jfloatArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let order = matting::input_order(&read_string(env, &route)?)?;
        let tensor = JOBS.with(handle, |job| {
            let time = job.writer.next_time()?;
            let need = need(
                &job.media,
                &crate::model::Clip::default(),
                time,
                (MODEL_SIDE, MODEL_SIDE),
                false,
            );
            let origin = FileOrigin::new(&mut *env, origin);
            let frames = job.sources.frames(&origin, [&need])?;
            let frame = frames
                .first()
                .ok_or("The source produced no picture for matting")?;
            Ok::<_, String>(matting::model_input(frame, order))
        })??;
        new_floats(env, &tensor)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_appendMatting(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
    mask: JFloatArray,
) {
    guarded(&mut env, (), |env| {
        let length = env
            .get_array_length(&mask)
            .map_err(|error| error.to_string())?;
        if length as usize != MODEL_SIDE * MODEL_SIDE {
            return Err("LiteRT produced an invalid person mask".into());
        }
        let mask = read_floats(env, &mask)?;
        JOBS.with(handle, |job| job.writer.append(&mask))?
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_finishMatting(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let (matte, flicker) = JOBS.with(handle, |job| job.writer.finish())??;
        envelope(env, Ok(json!({"matte": matte, "edgeFlicker": flicker})))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_closeMatting(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) {
    JOBS.remove(handle);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_npuOutputAgrees(
    mut env: JNIEnv,
    _this: JObject,
    reference: JFloatArray,
    candidate: JFloatArray,
) -> jboolean {
    guarded(&mut env, JNI_FALSE, |env| {
        let reference = read_floats(env, &reference)?;
        let candidate = read_floats(env, &candidate)?;
        Ok(if outputs_agree(&reference, &candidate) {
            JNI_TRUE
        } else {
            JNI_FALSE
        })
    })
}
