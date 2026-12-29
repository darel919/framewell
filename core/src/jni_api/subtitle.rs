use super::boundary::{envelope, guarded, read_string};
use crate::subtitle::placement::{self, PlanRequest};
use crate::subtitle::write::{self, SidecarRequest};
use crate::subtitle::{self, Format};
use jni::JNIEnv;
use jni::objects::{JByteArray, JObject, JString};
use jni::sys::jstring;
use serde_json::Value;

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_SubtitleCore_parseDocument(
    mut env: JNIEnv,
    _this: JObject,
    format: JString,
    bytes: JByteArray,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let format = read_string(env, &format)?;
        let bytes = env.convert_byte_array(&bytes).map_err(|e| e.to_string())?;
        envelope(env, parse_document(&format, &bytes))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_SubtitleCore_planImport(
    mut env: JNIEnv,
    _this: JObject,
    request: JString,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let request = read_string(env, &request)?;
        envelope(env, plan_import(&request))
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_SubtitleCore_writeSidecar(
    mut env: JNIEnv,
    _this: JObject,
    request: JString,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let request = read_string(env, &request)?;
        envelope(env, write_sidecar(&request))
    })
}

fn parse_document(format: &str, bytes: &[u8]) -> Result<Value, String> {
    let format: Format =
        serde_json::from_value(Value::String(format.to_owned())).map_err(|e| e.to_string())?;
    let parsed = subtitle::parse(bytes, format).map_err(|e| e.to_string())?;
    serde_json::to_value(parsed).map_err(|e| e.to_string())
}

fn plan_import(request: &str) -> Result<Value, String> {
    let request: PlanRequest = serde_json::from_str(request).map_err(|e| e.to_string())?;
    let plan = placement::plan(request).map_err(|e| e.to_string())?;
    serde_json::to_value(plan).map_err(|e| e.to_string())
}

fn write_sidecar(request: &str) -> Result<Value, String> {
    let request: SidecarRequest = serde_json::from_str(request).map_err(|e| e.to_string())?;
    Ok(Value::String(write::sidecar(request.format, &request.cues)))
}
