#![cfg(target_os = "android")]

use super::boundary::{guarded, new_ints, read_string};
use super::origin::FileOrigin;
use super::sources::SOURCES;
use crate::model::{Project, TextStyle};
use crate::render::scopes::capture::capture;
use crate::render::scopes::layout::flatten;
use crate::render::scopes::replay::Titles;
use crate::render::scopes::tap::Tap;
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{jintArray, jlong};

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
    sources: jlong,
    origin: JObject,
) -> jintArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let project: Project =
            serde_json::from_str(&read_string(env, &project_json)?).map_err(|e| e.to_string())?;
        let tap_name = read_string(env, &tap_name)?;
        let tap = Tap::parse(&tap_name).ok_or_else(|| format!("scope.unknownTap: {tap_name}"))?;
        let clip_id = Some(read_string(env, &clip_id)?).filter(|id| !id.is_empty());
        let measured = SOURCES.with(sources, |held| {
            let files = FileOrigin::new(&mut *env, origin);
            capture(
                &project,
                tap,
                clip_id.as_deref(),
                time_us,
                held,
                &files,
                &files,
            )
        })??;
        new_ints(env, &flatten(&measured))
    })
}
