use super::boundary::{guarded, new_ints, read_string};
use super::origin::FileOrigin;
use super::sources::SOURCES;
use crate::model::{Project, Us};
use crate::render::software::preview::{preview_frame, preview_needs};
use crate::render::sources::Sources;
use crate::trace;
use jni::JNIEnv;
use jni::objects::{JBooleanArray, JObject, JString};
#[cfg(target_os = "android")]
use jni::sys::jint;
use jni::sys::{jintArray, jlong};

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_softwareFrame(
    mut env: JNIEnv,
    _this: JObject,
    project_json: JString,
    time_us: jlong,
    sources: jlong,
    origin: JObject,
    matte_unavailable: JBooleanArray,
) -> jintArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let project_json = read_string(env, &project_json)?;
        let (frame, missing_matte) = SOURCES.with(sources, |held| {
            let origin = FileOrigin::new(&mut *env, origin);
            software_frame(&project_json, time_us, held, &origin)
        })??;
        env.set_boolean_array_region(&matte_unavailable, 0, &[u8::from(missing_matte)])
            .map_err(|error| error.to_string())?;
        new_ints(env, &frame)
    })
}

fn software_frame(
    project_json: &str,
    time_us: Us,
    sources: &mut Sources,
    origin: &FileOrigin<'_, '_, '_>,
) -> Result<(Vec<i32>, bool), String> {
    let project: Project = serde_json::from_str(project_json).map_err(|e| e.to_string())?;
    #[cfg(target_os = "android")]
    if crate::render::mastering::managed(&project) || crate::matting::has_visible(&project) {
        let (frame, matte_unavailable) = crate::render::software::preview::mastered_frame(
            &project,
            time_us,
            sources,
            origin,
            &|style, size, scale| origin.text(style, size, scale),
        )?;
        trace::cpu_copy("software-composite", "preview", frame.len() * 4);
        return Ok((frame, matte_unavailable));
    }
    let needs = preview_needs(&project, time_us)?;
    let pixels = sources.pixels(origin, &needs)?;
    let frame = preview_frame(&project, time_us, &pixels)?;
    trace::cpu_copy("software-composite", "preview", frame.len() * 4);
    Ok((frame, false))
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

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_drawSoftwareHdr(
    mut env: JNIEnv,
    _this: JObject,
    project_json: JString,
    time_us: jlong,
    sources: jlong,
    origin: JObject,
    hdr: jint,
) -> jintArray {
    use crate::model::ColourTransfer;
    use crate::monitor::HdrTransfer;

    guarded(&mut env, std::ptr::null_mut(), |env| {
        let transfer = HdrTransfer::from_request(hdr).ok_or("Invalid external HDR transfer")?;
        let colour = match transfer {
            HdrTransfer::Pq => ColourTransfer::Pq,
            HdrTransfer::Hlg => ColourTransfer::Hlg,
        };
        let project: Project =
            serde_json::from_str(&read_string(env, &project_json)?).map_err(|e| e.to_string())?;
        let (width, height, words) = SOURCES.with(sources, |held| {
            let origin = FileOrigin::new(&mut *env, origin);
            crate::render::software::preview::mastered_program_words(
                &project,
                time_us,
                held,
                &origin,
                &|style, size, scale| origin.text(style, size, scale),
                colour,
            )
        })??;
        let mut frame = vec![0, width as i32, height as i32, 0, 0];
        frame.extend(words);
        new_ints(env, &frame)
    })
}
