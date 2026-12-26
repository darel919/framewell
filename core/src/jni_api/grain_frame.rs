use super::boundary::{guarded, write_floats};
use crate::render::grain::frame_layers;
use jni::JNIEnv;
use jni::objects::{JFloatArray, JObject};
use jni::sys::jlong;

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_render_visual_GrainFrameNative_layers(
    mut env: JNIEnv,
    _this: JObject,
    presentation_time_us: jlong,
    out: JFloatArray,
) {
    guarded(&mut env, (), |env| {
        write_floats(env, &out, &frame_layers(presentation_time_us))
    })
}
