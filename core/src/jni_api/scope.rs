#![cfg(target_os = "android")]

use super::boundary::{guarded, new_ints, read_string};
use super::origin::FileOrigin;
use super::sources::SOURCES;
use crate::model::{Project, Renderer, TextStyle};
use crate::render::scopes::capture::{CaptureRequest, capture_with_options};
use crate::render::scopes::layout::flatten;
use crate::render::scopes::plan::ScopePlanOptions;
use crate::render::scopes::replay::Titles;
use crate::render::scopes::tap::Tap;
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{jboolean, jint, jintArray, jlong};

impl Titles for FileOrigin<'_, '_, '_> {
    fn title(
        &self,
        style: &TextStyle,
        size: (usize, usize),
        scale: f32,
    ) -> Result<Vec<i32>, String> {
        self.text(style, size, scale)
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_render_scopes_ScopeNative_analyzeTap(
    mut env: JNIEnv,
    _this: JObject,
    project_json: JString,
    time_us: jlong,
    tap_name: JString,
    clip_id: JString,
    height_limit: jint,
    use_proxies: jboolean,
    effects: jboolean,
    native_preview: jboolean,
    zero_copy: jboolean,
    renderer_name: JString,
    proxy_revision: JString,
    sources: jlong,
    origin: JObject,
) -> jintArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let project: Project =
            serde_json::from_str(&read_string(env, &project_json)?).map_err(|e| e.to_string())?;
        let tap_name = read_string(env, &tap_name)?;
        let tap = Tap::parse(&tap_name).ok_or_else(|| format!("scope.unknownTap: {tap_name}"))?;
        let clip_id = Some(read_string(env, &clip_id)?).filter(|id| !id.is_empty());
        let renderer_json = read_string(env, &renderer_name)?;
        let renderer: Renderer = serde_json::from_value(serde_json::Value::String(renderer_json))
            .map_err(|error| error.to_string())?;
        let proxy_revision = read_string(env, &proxy_revision)?;
        let options = ScopePlanOptions {
            exact_preview: true,
            height_limit: (height_limit >= 0).then_some(i64::from(height_limit)),
            use_proxies: use_proxies == jni::sys::JNI_TRUE,
            effects: effects == jni::sys::JNI_TRUE,
            native_preview: native_preview == jni::sys::JNI_TRUE,
            zero_copy: zero_copy == jni::sys::JNI_TRUE,
            renderer: Some(renderer),
            proxy_revision,
        };
        let measured = SOURCES.with(sources, |held| {
            let files = FileOrigin::new(&mut *env, origin);
            capture_with_options(CaptureRequest {
                project: &project,
                tap,
                clip_id: clip_id.as_deref(),
                time_us,
                options,
                sources: held,
                origin: &files,
                titles: &files,
            })
        })??;
        new_ints(env, &flatten(&measured))
    })
}
