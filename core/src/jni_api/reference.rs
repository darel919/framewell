use super::boundary::{guarded, read_string};
use crate::model::Generator;
use crate::reference::generator;
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{jint, jintArray};

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_render_generator_GeneratorNative_pixels(
    mut env: JNIEnv,
    _this: JObject,
    generator_json: JString,
    width: jint,
    height: jint,
) -> jintArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let json = read_string(env, &generator_json)?;
        let spec: Generator = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        let pixels = generator::image(&spec, width, height);
        new_pixels(env, &pixels)
    })
}

fn new_pixels(env: &mut JNIEnv, pixels: &[u32]) -> Result<jintArray, String> {
    let values: Vec<jint> = pixels.iter().map(|&pixel| pixel as jint).collect();
    let array = env
        .new_int_array(values.len() as jint)
        .map_err(|e| e.to_string())?;
    env.set_int_array_region(&array, 0, &values)
        .map_err(|e| e.to_string())?;
    Ok(array.into_raw())
}
