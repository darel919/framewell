use jni::JNIEnv;
use jni::objects::{JFloatArray, JString};
use jni::sys::{jfloatArray, jlongArray, jstring};
use serde_json::{Value, json};
use std::panic::{AssertUnwindSafe, catch_unwind};

const EXCEPTION: &str = "app/framewell/engine/CoreException";

pub fn guarded<R>(
    env: &mut JNIEnv,
    fallback: R,
    body: impl FnOnce(&mut JNIEnv) -> Result<R, String>,
) -> R {
    let outcome = catch_unwind(AssertUnwindSafe(|| body(env)));
    let message = match outcome {
        Ok(Ok(value)) => return value,
        Ok(Err(message)) => message,
        Err(_) => "The editing core hit an internal error".to_owned(),
    };
    if env.throw_new(EXCEPTION, message).is_err() {
        env.exception_clear().ok();
    }
    fallback
}

pub fn read_string(env: &mut JNIEnv, value: &JString) -> Result<String, String> {
    env.get_string(value)
        .map(Into::into)
        .map_err(|e| e.to_string())
}

pub fn envelope(env: &mut JNIEnv, result: Result<Value, String>) -> Result<jstring, String> {
    let body = match result {
        Ok(data) => json!({ "ok": true, "data": data }),
        Err(error) => json!({ "ok": false, "error": error }),
    };
    env.new_string(body.to_string())
        .map(|s| s.into_raw())
        .map_err(|e| e.to_string())
}

pub fn read_floats(env: &mut JNIEnv, array: &JFloatArray) -> Result<Vec<f32>, String> {
    let length = env.get_array_length(array).map_err(|e| e.to_string())?;
    let mut values = vec![0.0; length as usize];
    env.get_float_array_region(array, 0, &mut values)
        .map_err(|e| e.to_string())?;
    Ok(values)
}

pub fn new_floats(env: &mut JNIEnv, values: &[f32]) -> Result<jfloatArray, String> {
    let array = env
        .new_float_array(values.len() as i32)
        .map_err(|e| e.to_string())?;
    env.set_float_array_region(&array, 0, values)
        .map_err(|e| e.to_string())?;
    Ok(array.into_raw())
}

pub fn new_longs(env: &mut JNIEnv, values: &[i64]) -> Result<jlongArray, String> {
    let array = env
        .new_long_array(values.len() as i32)
        .map_err(|e| e.to_string())?;
    env.set_long_array_region(&array, 0, values)
        .map_err(|e| e.to_string())?;
    Ok(array.into_raw())
}
