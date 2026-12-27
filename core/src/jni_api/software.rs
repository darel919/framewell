use super::boundary::{guarded, new_ints, read_string};
use super::origin::FileOrigin;
use super::sources::SOURCES;
use crate::model::{Project, Us};
use crate::render::software::Degraded;
use crate::render::software::preview::{preview_frame_with_proxies, preview_needs_with_proxies};
use crate::render::sources::Sources;
use crate::trace;
use jni::JNIEnv;
use jni::objects::{JBooleanArray, JObject, JString};
use jni::sys::jint;
use jni::sys::{jboolean, jintArray, jlong};

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_softwareFrame(
    mut env: JNIEnv,
    _this: JObject,
    project_json: JString,
    time_us: jlong,
    use_proxies: jboolean,
    sources: jlong,
    origin: JObject,
    status_flags: JBooleanArray,
    hdr: jint,
) -> jintArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let project_json = read_string(env, &project_json)?;
        let (frame, degraded) = SOURCES.with(sources, |held| {
            let origin = FileOrigin::new(&mut *env, origin);
            software_frame(&project_json, time_us, use_proxies != 0, held, &origin, hdr)
        })??;
        env.set_boolean_array_region(
            &status_flags,
            0,
            &[u8::from(degraded.matte), u8::from(degraded.grade)],
        )
        .map_err(|error| error.to_string())?;
        new_ints(env, &frame)
    })
}

fn software_frame(
    project_json: &str,
    time_us: Us,
    use_proxies: bool,
    sources: &mut Sources,
    origin: &FileOrigin<'_, '_, '_>,
    _hdr: jint,
) -> Result<(Vec<i32>, Degraded), String> {
    let project: Project = serde_json::from_str(project_json).map_err(|e| e.to_string())?;
    #[cfg(target_os = "android")]
    if crate::render::mastering::managed(&project) || crate::matting::has_visible(&project) {
        let (frame, degraded) = crate::render::software::preview::mastered_frame(
            &project,
            time_us,
            sources,
            origin,
            &|style, size, scale| origin.text(style, size, scale),
            use_proxies,
            crate::monitor::HdrTransfer::from_request(_hdr).map(|transfer| match transfer {
                crate::monitor::HdrTransfer::Pq => crate::model::ColourTransfer::Pq,
                crate::monitor::HdrTransfer::Hlg => crate::model::ColourTransfer::Hlg,
            }),
        )?;
        trace::cpu_copy("software-composite", "preview", frame.len() * 4);
        return Ok((frame, degraded));
    }
    let needs = preview_needs_with_proxies(&project, time_us, use_proxies)?;
    let pixels = sources.pixels(origin, &needs)?;
    let (frame, degraded) = preview_frame_with_proxies(&project, time_us, &pixels, use_proxies)?;
    trace::cpu_copy("software-composite", "preview", frame.len() * 4);
    Ok((frame, degraded))
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_inspectSoftwareFrame(
    mut env: JNIEnv,
    _this: JObject,
    project_json: JString,
    time_us: jlong,
    inspection_json: JString,
    sources: jlong,
    origin: JObject,
) -> jintArray {
    use crate::render::software::inspection::{Inspection, inspect_frame};

    guarded(&mut env, std::ptr::null_mut(), |env| {
        let project: Project =
            serde_json::from_str(&read_string(env, &project_json)?).map_err(|e| e.to_string())?;
        let inspection: Inspection = serde_json::from_str(&read_string(env, &inspection_json)?)
            .map_err(|e| e.to_string())?;
        let frame = SOURCES.with(sources, |held| {
            let origin = FileOrigin::new(&mut *env, origin);
            inspect_frame(
                &project,
                time_us,
                inspection,
                held,
                &origin,
                &|style, size, scale| origin.text(style, size, scale),
            )
        })??;
        new_ints(env, &frame)
    })
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_masterComparisonFrame(
    mut env: JNIEnv,
    _this: JObject,
    project_json: JString,
    time_us: jlong,
    request_json: JString,
    sources: jlong,
    origin: JObject,
) -> jintArray {
    use crate::render::software::{ComparisonRequest, comparison_pixels};

    guarded(&mut env, std::ptr::null_mut(), |env| {
        let project: Project =
            serde_json::from_str(&read_string(env, &project_json)?).map_err(|e| e.to_string())?;
        let request: ComparisonRequest =
            serde_json::from_str(&read_string(env, &request_json)?).map_err(|e| e.to_string())?;
        let values = SOURCES.with(sources, |held| {
            let origin = FileOrigin::new(&mut *env, origin);
            comparison_pixels(
                &project,
                &request,
                time_us,
                held,
                &origin,
                &|style, size, scale| origin.text(style, size, scale),
            )
        })??;
        new_ints(env, &values)
    })
}
