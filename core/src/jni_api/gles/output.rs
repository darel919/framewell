use super::draw_frame;
use crate::jni_api::boundary::{guarded, new_ints};
use crate::jni_api::software_frames;
use crate::monitor::{HdrTransfer, SdrViewing, Viewport};
use crate::render::gles::android::external_window::ExternalWindow;
use crate::render::gles::android::shared::{self, Destination, External};
use jni::JNIEnv;
use jni::objects::{JIntArray, JObject};
use jni::sys::{JNI_TRUE, jboolean, jint, jintArray, jlong};
use std::cell::RefCell;

thread_local! {
    static EXTERNAL: RefCell<Option<External>> = const { RefCell::new(None) };
    static WINDOW: RefCell<Option<(jlong, ExternalWindow)>> = const { RefCell::new(None) };
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_drawGpu(
    mut env: JNIEnv,
    _this: JObject,
    time_us: jlong,
    sources: jlong,
    origin: JObject,
) -> jintArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let (fault, token, local_us) = draw_frame(env, time_us, sources, origin, true)?;
        let value = token.unwrap_or(0);
        new_ints(
            env,
            &[
                i32::from(fault),
                match token {
                    None => 0,
                    Some(0) => 1,
                    Some(_) => 2,
                },
                value as i32,
                (value >> 32) as i32,
                local_us as i32,
                (local_us >> 32) as i32,
            ],
        )
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_openHdr(
    mut env: JNIEnv,
    _this: JObject,
    surface: JObject,
    hdr: jint,
) {
    guarded(&mut env, (), |env| {
        EXTERNAL.set(None);
        WINDOW.set(None);
        let transfer = HdrTransfer::from_request(hdr).ok_or("external.invalidHdrTransfer")?;
        WINDOW.set(Some((
            0,
            ExternalWindow::open(env, &surface, Some(transfer))?,
        )));
        Ok(())
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_presentHdr(
    mut env: JNIEnv,
    _this: JObject,
    surface: JObject,
    surface_key: jlong,
    hdr: jint,
    frame: JIntArray,
    viewport: JIntArray,
    offset: jint,
    presentation_time_us: jlong,
) -> jlong {
    guarded(&mut env, 0, |env| {
        const HEADER: i32 = 5;
        let start = offset
            .checked_add(HEADER)
            .filter(|_| offset >= 0)
            .ok_or("external.invalidHdrOffset")?;
        let mut extent = [0; 2];
        env.get_int_array_region(&frame, offset + 1, &mut extent)
            .map_err(|error| error.to_string())?;
        let viewport = read_viewport(env, &viewport)?;
        let [width, height] = extent;
        let count = (width.max(0) as usize)
            .checked_mul(height.max(0) as usize)
            .filter(|&count| count != 0)
            .ok_or("external.invalidHdrSize")?;
        if env
            .get_array_length(&frame)
            .map_err(|error| error.to_string())? as usize
            != count + start as usize
        {
            return Err("external.hdrFrameLength".into());
        }
        let mut data = Vec::new();
        data.try_reserve_exact(count)
            .map_err(|error| error.to_string())?;
        data.resize(count, 0);
        env.get_int_array_region(&frame, start, &mut data)
            .map_err(|error| error.to_string())?;
        let transfer = HdrTransfer::from_request(hdr).ok_or("external.invalidHdrTransfer")?;
        with_window(env, &surface, surface_key, Some(transfer), |_, window| {
            window.hdr((width, height), viewport, &data, presentation_time_us)
        })
        .map(|time| time as jlong)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_presentSoftwareSdr(
    mut env: JNIEnv,
    _this: JObject,
    surface: JObject,
    frame_handle: jlong,
    surface_key: jlong,
    viewport: JIntArray,
    presentation_time_us: jlong,
) -> jlong {
    guarded(&mut env, 0, |env| {
        let frame = software_frames::get(frame_handle)?;
        let extent = (
            i32::try_from(frame.width).map_err(|error| error.to_string())?,
            i32::try_from(frame.height).map_err(|error| error.to_string())?,
        );
        let viewport = (!viewport.is_null())
            .then(|| read_viewport(env, &viewport))
            .transpose()?;
        with_window(
            env,
            &surface,
            surface_key,
            None,
            |_, window| match viewport {
                Some(viewport) => {
                    window.argb_pixels(frame.pixels(), extent, viewport, presentation_time_us)
                }
                None => window.argb_fitted(frame.pixels(), extent, presentation_time_us),
            },
        )
        .map(|time| time as jlong)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_presentSoftwareHdr(
    mut env: JNIEnv,
    _this: JObject,
    surface: JObject,
    frame_handle: jlong,
    surface_key: jlong,
    hdr: jint,
    viewport: JIntArray,
    presentation_time_us: jlong,
) -> jlong {
    guarded(&mut env, 0, |env| {
        let transfer = HdrTransfer::from_request(hdr).ok_or("external.invalidHdrTransfer")?;
        let frame = software_frames::get(frame_handle)?;
        if frame.hdr_request != hdr || frame.hdr_offset != Some(frame.pixel_count) {
            return Err("external.softwareHdrUnavailable".into());
        }
        let width = i32::try_from(frame.width).map_err(|error| error.to_string())?;
        let height = i32::try_from(frame.height).map_err(|error| error.to_string())?;
        let start = frame
            .hdr_offset
            .and_then(|offset| offset.checked_add(5))
            .ok_or("external.invalidHdrOffset")?;
        let end = start
            .checked_add(frame.pixel_count)
            .filter(|end| *end == frame.pixels().len())
            .ok_or("external.invalidHdrSize")?;
        let words = frame
            .pixels()
            .get(start..end)
            .ok_or("external.invalidHdrSize")?;
        let viewport = read_viewport(env, &viewport)?;
        with_window(env, &surface, surface_key, Some(transfer), |_, window| {
            window.hdr((width, height), viewport, words, presentation_time_us)
        })
        .map(|time| time as jlong)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_presentSlate(
    mut env: JNIEnv,
    _this: JObject,
    surface: JObject,
    surface_key: jlong,
    hdr: jint,
    viewport: JIntArray,
    pattern: jboolean,
) -> jlong {
    guarded(&mut env, 0, |env| {
        let area = (!viewport.is_null())
            .then(|| read_viewport(env, &viewport))
            .transpose()?;
        let transfer = HdrTransfer::from_request(hdr);
        let pattern = pattern == JNI_TRUE;
        let shared = EXTERNAL.with_borrow_mut(|slot| {
            slot.as_mut()
                .filter(|window| window.matches_surface(surface_key, transfer))
                .map(|window| window.slate(pattern, area))
        });
        shared
            .unwrap_or_else(|| {
                with_window(env, &surface, surface_key, transfer, |_, window| {
                    window.slate(pattern, area)
                })
            })
            .map(|time| time as jlong)
    })
}

fn with_window<T>(
    env: &mut JNIEnv,
    surface: &JObject,
    surface_key: jlong,
    transfer: Option<HdrTransfer>,
    draw: impl FnOnce(&mut JNIEnv, &mut ExternalWindow) -> Result<T, String>,
) -> Result<T, String> {
    EXTERNAL.set(None);
    WINDOW.with_borrow_mut(|slot| {
        if slot.as_ref().is_none_or(|(key, window)| {
            (*key != surface_key && *key != 0) || window.transfer() != transfer
        }) {
            *slot = None;
            *slot = Some((surface_key, ExternalWindow::open(env, surface, transfer)?));
        }
        let (key, window) = slot.as_mut().ok_or("external.closed")?;
        *key = surface_key;
        draw(env, window)
    })
}

fn read_viewport(env: &JNIEnv, viewport: &JIntArray) -> Result<Viewport, String> {
    let mut area = [0; 4];
    env.get_int_array_region(viewport, 0, &mut area)
        .map_err(|error| error.to_string())?;
    let [x, y, width, height] = area.map(|value| value.max(0) as u32);
    Ok(Viewport {
        x,
        y,
        width,
        height,
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_closeHdr(
    mut env: JNIEnv,
    _this: JObject,
) {
    guarded(&mut env, (), |_| {
        EXTERNAL.set(None);
        WINDOW.set(None);
        Ok(())
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_presentShared(
    mut env: JNIEnv,
    _this: JObject,
    surface: JObject,
    token: jlong,
    surface_key: jlong,
    hdr: jint,
    viewport: JIntArray,
    viewing: jint,
    presentation_time_us: jlong,
) -> jlong {
    guarded(&mut env, 0, |env| {
        WINDOW.set(None);
        let destination = Destination {
            token: token as u64,
            surface_key,
            hdr: HdrTransfer::from_request(hdr),
            viewport: read_viewport(env, &viewport)?,
            viewing: SdrViewing::from_request(viewing).ok_or("external.invalidViewing")?,
            presentation_time_us,
        };
        EXTERNAL
            .with_borrow_mut(|external| shared::present(external, env, &surface, destination))
            .map(|time| time as jlong)
    })
}
