#![cfg(target_os = "android")]

use super::boundary::{guarded, new_ints, read_string, with_ints_mut};
use super::origin::FileOrigin;
use super::sources::SOURCES;
use crate::model::{Project, Us};
use crate::render::sources::Sources;
use crate::trace;
use jni::JNIEnv;
use jni::objects::{JBooleanArray, JIntArray, JObject, JString};
use jni::sys::jint;
use jni::sys::{jboolean, jintArray, jlong};

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_softwareFrame(
    mut env: JNIEnv,
    _this: JObject,
    project_json: JString,
    time_us: jlong,
    width: jint,
    height: jint,
    use_proxies: jboolean,
    sources: jlong,
    origin: JObject,
    output: JIntArray,
    status_flags: JBooleanArray,
    hdr: jint,
) -> jint {
    guarded(&mut env, 0, |env| {
        let project_json = read_string(env, &project_json)?;
        let width = usize::try_from(width).map_err(|error| error.to_string())?;
        let height = usize::try_from(height).map_err(|error| error.to_string())?;
        let frame = SOURCES.with(sources, |held| {
            let origin = FileOrigin::new(&mut *env, origin);
            software_frame(&project_json, time_us, use_proxies != 0, held, &origin, hdr)
        })??;
        let expected_size = (width, height);
        let written = with_ints_mut(env, &output, |values| {
            frame.write_into(expected_size, values)
        })?;
        let degraded = frame.degraded();
        env.set_boolean_array_region(
            &status_flags,
            0,
            &[u8::from(degraded.matte), u8::from(degraded.grade)],
        )
        .map_err(|error| error.to_string())?;
        trace::cpu_copy("software-composite", "preview", written.saturating_mul(4));
        i32::try_from(written).map_err(|error| error.to_string())
    })
}

fn software_frame(
    project_json: &str,
    time_us: Us,
    use_proxies: bool,
    sources: &mut Sources,
    origin: &FileOrigin<'_, '_, '_>,
    hdr: jint,
) -> Result<crate::render::software::preview::MasteredFrame, String> {
    let project: Project = serde_json::from_str(project_json).map_err(|e| e.to_string())?;
    crate::render::software::preview::mastered_frame(
        &project,
        time_us,
        sources,
        origin,
        &|style, size, scale| origin.text(style, size, scale),
        use_proxies,
        crate::monitor::HdrTransfer::from_request(hdr).map(|transfer| match transfer {
            crate::monitor::HdrTransfer::Pq => crate::model::ColourTransfer::Pq,
            crate::monitor::HdrTransfer::Hlg => crate::model::ColourTransfer::Hlg,
        }),
    )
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
