use jni::JNIEnv;
use jni::objects::{JFloatArray, JIntArray, JString};
use jni::sys::{jfloatArray, jintArray, jlongArray, jstring};
use serde_json::{Value, json};
use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};

const EXCEPTION: &str = "app/framewell/engine/CoreException";
const INTERNAL_ERROR: &str = "The editing core hit an internal error";
const UNNAMED_PANIC: &str = "the panic carried no message";
const MAX_PANIC_DETAIL_CHARS: usize = 256;

pub fn guarded<R>(
    env: &mut JNIEnv,
    fallback: R,
    body: impl FnOnce(&mut JNIEnv) -> Result<R, String>,
) -> R {
    let outcome = catch_unwind(AssertUnwindSafe(|| body(env)));
    let message = match outcome {
        Ok(Ok(value)) => return value,
        Ok(Err(message)) => message,
        Err(payload) => panic_message(payload.as_ref()),
    };
    if env.throw_new(EXCEPTION, message).is_err() {
        env.exception_clear().ok();
    }
    fallback
}

fn panic_message(payload: &(dyn Any + Send)) -> String {
    let detail = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .map(single_line_detail)
        .filter(|detail| !detail.is_empty())
        .unwrap_or_else(|| UNNAMED_PANIC.to_owned());
    format!("{INTERNAL_ERROR}: {detail}")
}

fn single_line_detail(text: &str) -> String {
    text.split(|ch: char| ch.is_whitespace() || ch.is_control())
        .filter(|word| !word.is_empty())
        .flat_map(|word| word.chars().chain(std::iter::once(' ')))
        .take(MAX_PANIC_DETAIL_CHARS)
        .collect::<String>()
        .trim_end()
        .to_owned()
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

pub fn new_ints(env: &mut JNIEnv, values: &[i32]) -> Result<jintArray, String> {
    let array = env
        .new_int_array(values.len() as i32)
        .map_err(|e| e.to_string())?;
    env.set_int_array_region(&array, 0, values)
        .map_err(|e| e.to_string())?;
    Ok(array.into_raw())
}

pub fn new_floats(env: &mut JNIEnv, values: &[f32]) -> Result<jfloatArray, String> {
    let array = env
        .new_float_array(values.len() as i32)
        .map_err(|e| e.to_string())?;
    env.set_float_array_region(&array, 0, values)
        .map_err(|e| e.to_string())?;
    Ok(array.into_raw())
}

pub fn read_ints(env: &mut JNIEnv, array: &JIntArray) -> Result<Vec<i32>, String> {
    let length = env.get_array_length(array).map_err(|e| e.to_string())?;
    let mut values = vec![0; length as usize];
    env.get_int_array_region(array, 0, &mut values)
        .map_err(|e| e.to_string())?;
    Ok(values)
}

pub fn write_floats(env: &mut JNIEnv, array: &JFloatArray, values: &[f32]) -> Result<(), String> {
    let length = env.get_array_length(array).map_err(|e| e.to_string())?;
    expect_length(length, values.len())?;
    env.set_float_array_region(array, 0, values)
        .map_err(|e| e.to_string())
}

pub fn write_ints(env: &mut JNIEnv, array: &JIntArray, values: &[i32]) -> Result<(), String> {
    let length = env.get_array_length(array).map_err(|e| e.to_string())?;
    expect_length(length, values.len())?;
    env.set_int_array_region(array, 0, values)
        .map_err(|e| e.to_string())
}

fn expect_length(actual: i32, expected: usize) -> Result<(), String> {
    if actual as usize == expected {
        Ok(())
    } else {
        Err(format!(
            "expected a buffer of {expected} values but it holds {actual}"
        ))
    }
}

pub fn new_longs(env: &mut JNIEnv, values: &[i64]) -> Result<jlongArray, String> {
    let array = env
        .new_long_array(values.len() as i32)
        .map_err(|e| e.to_string())?;
    env.set_long_array_region(&array, 0, values)
        .map_err(|e| e.to_string())?;
    Ok(array.into_raw())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::UnwindSafe;

    fn payload_of(panic: impl FnOnce() + UnwindSafe) -> Box<dyn Any + Send> {
        catch_unwind(panic).expect_err("the closure should panic")
    }

    #[test]
    fn literal_panic_message_reaches_the_error() {
        let payload = payload_of(|| panic!("index table is corrupt"));
        assert_eq!(
            panic_message(payload.as_ref()),
            "The editing core hit an internal error: index table is corrupt",
        );
    }

    #[test]
    fn formatted_panic_message_reaches_the_error() {
        let payload = payload_of(|| panic!("clip {} has no media", 7));
        assert_eq!(
            panic_message(payload.as_ref()),
            "The editing core hit an internal error: clip 7 has no media",
        );
    }

    #[test]
    fn panic_without_text_still_yields_a_named_error() {
        let payload = payload_of(|| std::panic::panic_any(42_u32));
        assert_eq!(
            panic_message(payload.as_ref()),
            "The editing core hit an internal error: the panic carried no message",
        );
    }

    #[test]
    fn oversized_multi_line_panic_message_is_flattened_and_bounded() {
        let text = format!("line one\nline two\t{}", "x".repeat(10_000));
        let payload = payload_of(move || panic!("{text}"));
        let prefix = "The editing core hit an internal error: ";
        let lead = "line one line two ";
        let expected = format!(
            "{prefix}{lead}{}",
            "x".repeat(MAX_PANIC_DETAIL_CHARS - lead.len())
        );
        assert_eq!(panic_message(payload.as_ref()), expected);
    }
}
