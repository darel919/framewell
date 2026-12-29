#![cfg(target_os = "android")]

use super::boundary::{guarded, new_ints, new_longs, read_string};
use super::origin::FileOrigin;
use super::software_frames::{self, SoftwareFrame};
use super::sources::SOURCES;
use crate::model::{Project, Us};
use crate::render::sources::Sources;
use crate::trace;
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::jint;
use jni::sys::{jboolean, jintArray, jlong, jlongArray};

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_softwareFrame(
    mut env: JNIEnv,
    _this: JObject,
    project_json: JString,
    time_us: jlong,
    use_proxies: jboolean,
    output_height: jint,
    sources: jlong,
    origin: JObject,
    hdr: jint,
) -> jlongArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let project_json = read_string(env, &project_json)?;
        if hdr != 0 && crate::monitor::HdrTransfer::from_request(hdr).is_none() {
            return Err("external.invalidHdrTransfer".into());
        }
        let output_height = match output_height {
            0 => None,
            value if value > 0 => Some(usize::try_from(value).map_err(|error| error.to_string())?),
            _ => return Err("softwarePreview.invalidOutputHeight".into()),
        };
        let frame = SOURCES.with(sources, |held| {
            let origin = FileOrigin::new(&mut *env, origin);
            software_frame(
                &project_json,
                time_us,
                use_proxies != 0,
                output_height,
                held,
                &origin,
                hdr,
            )
        })??;
        let (width, height) = frame.size();
        let pixel_count = width
            .checked_mul(height)
            .ok_or_else(|| "softwarePreview.frameSizeOverflow".to_owned())?;
        let output_size = if hdr == 0 {
            pixel_count
        } else {
            pixel_count
                .checked_mul(2)
                .and_then(|count| count.checked_add(HDR_HEADER_VALUES))
                .ok_or_else(|| "softwarePreview.frameSizeOverflow".to_owned())?
        };
        let mut buffer = software_frames::buffer(output_size)?;
        let written = frame.write_into((width, height), buffer.values_mut())?;
        let degraded = frame.degraded();
        trace::cpu_copy("software-composite", "preview", written.saturating_mul(4));
        let tail_offset = crate::render::software::preview::hdr_tail_offset(
            hdr != 0,
            pixel_count,
            output_size,
            written,
        );
        let frame_width = width;
        let frame_height = height;
        let width = i64::try_from(frame_width).map_err(|error| error.to_string())?;
        let height = i64::try_from(frame_height).map_err(|error| error.to_string())?;
        let handle = software_frames::insert(SoftwareFrame::new(
            frame_width,
            frame_height,
            pixel_count,
            hdr,
            tail_offset,
            buffer,
        ))?;
        let result = new_longs(
            env,
            &[
                handle,
                width,
                height,
                i64::from(u8::from(degraded.matte)),
                i64::from(u8::from(degraded.grade)),
                tail_offset.map_or(0, |_| i64::from(hdr)),
            ],
        );
        match result {
            Ok(array) => Ok(array),
            Err(error) => {
                software_frames::release(handle);
                Err(error)
            }
        }
    })
}

const HDR_HEADER_VALUES: usize = 5;

fn software_frame(
    project_json: &str,
    time_us: Us,
    use_proxies: bool,
    output_height: Option<usize>,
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
        output_height,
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
