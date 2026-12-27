mod hardware;
mod surface;

use super::boundary::{guarded, new_ints, read_string};
use super::origin::FileOrigin;
use super::sources::SOURCES;
use crate::model::{Project, Us};
use crate::monitor::{HdrTransfer, SdrViewing, Viewport};
use crate::render::fault::{GradeStatus, Intent, Session};
use crate::render::gles::android::monitor::{HdrWindow, monotonic_us};
use crate::render::gles::{FramePlan, frame_plan};
use crate::render::gpu_timing::{self, FrameGpuTime};
use crate::render::sources::Sources;
use jni::JNIEnv;
use jni::objects::{JIntArray, JObject, JString};
use jni::sys::{JNI_FALSE, JNI_TRUE, jboolean, jint, jintArray, jlong, jstring};
use std::cell::RefCell;
use std::collections::BTreeSet;
use surface::{DrawnFrame, Surface};

struct Preview {
    renderer: Surface,
    project: Project,
    size: (usize, usize),
    proxies: bool,
    effects: bool,
    session: Session,
    grade_unavailable: Vec<String>,
}

impl Preview {
    fn retune(&mut self, size: (usize, usize), proxies: bool, effects: bool) -> Result<(), String> {
        if size != self.size {
            self.renderer.resize(size)?;
            self.size = size;
        }
        self.proxies = proxies;
        self.effects = effects;
        Ok(())
    }

    fn draw(
        &mut self,
        time_us: Us,
        sources: &mut Sources,
        origin: &FileOrigin<'_, '_, '_>,
        capture: Option<i32>,
    ) -> Result<DrawnFrame, String> {
        let mut plan = frame_plan(
            &self.project,
            time_us,
            self.size,
            self.proxies,
            self.effects,
        )?;
        plan.rasterize_text(|style, size, scale| origin.text(style, size, scale))?;
        self.grade_unavailable.clear();
        let drawn = self.renderer.draw(
            &plan,
            sources,
            origin,
            capture,
            &mut self.session,
            &self.project,
        );
        self.grade_unavailable = unavailable_clips(&plan, &self.session);
        drawn
    }
}

fn unavailable_clips(plan: &FramePlan, session: &Session) -> Vec<String> {
    plan.layers
        .iter()
        .filter(|layer| session.grade_status(&layer.clip.id) == GradeStatus::Unavailable)
        .map(|layer| layer.clip.id.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

thread_local! {
    static PREVIEW: RefCell<Option<Preview>> = const { RefCell::new(None) };
    static HDR_WINDOW: RefCell<Option<HdrWindow>> = const { RefCell::new(None) };
}

fn with_preview<T>(run: impl FnOnce(&mut Preview) -> Result<T, String>) -> Result<T, String> {
    PREVIEW.with_borrow_mut(|slot| run(slot.as_mut().ok_or("Preview surface is closed")?))
}

fn preview_size(width: jint, height: jint) -> Result<(usize, usize), String> {
    if width <= 0 || height <= 0 {
        return Err("Invalid preview size".into());
    }
    Ok((width as usize, height as usize))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_openGlSurface(
    mut env: JNIEnv,
    _this: JObject,
    surface: JObject,
    project: JString,
    width: jint,
    height: jint,
    proxies: jboolean,
    effects: jboolean,
    zero_copy: jboolean,
    hdr: jboolean,
) {
    guarded(&mut env, (), |env| {
        PREVIEW.set(None);
        gpu_timing::clear();
        let size = preview_size(width, height)?;
        let project = read_string(env, &project)?;
        let project = serde_json::from_str(&project).map_err(|e| e.to_string())?;
        PREVIEW.set(Some(Preview {
            renderer: Surface::open(
                env,
                &surface,
                &project,
                size,
                zero_copy == JNI_TRUE,
                hdr == JNI_TRUE,
            )?,
            project,
            size,
            proxies: proxies == JNI_TRUE,
            effects: effects == JNI_TRUE,
            session: Session::new(Intent::Interactive),
            grade_unavailable: Vec::new(),
        }));
        Ok(())
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_drawOpenGl(
    mut env: JNIEnv,
    _this: JObject,
    time_us: jlong,
    sources: jlong,
    origin: JObject,
) -> jboolean {
    guarded(&mut env, JNI_FALSE, |env| {
        let (fault, _, _) = draw_frame(env, time_us, sources, origin, None)?;
        Ok(if fault { JNI_TRUE } else { JNI_FALSE })
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_takePreviewCopyWarning(
    mut env: JNIEnv,
    _this: JObject,
) -> jboolean {
    guarded(&mut env, JNI_FALSE, |_| {
        with_preview(|preview| {
            Ok(if preview.renderer.take_copy_warning() {
                JNI_TRUE
            } else {
                JNI_FALSE
            })
        })
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_openGlHdrDrawn(
    mut env: JNIEnv,
    _this: JObject,
) -> jboolean {
    guarded(&mut env, JNI_FALSE, |_| {
        Ok(PREVIEW.with_borrow(|slot| {
            if slot
                .as_ref()
                .is_some_and(|preview| preview.renderer.hdr_presented())
            {
                JNI_TRUE
            } else {
                JNI_FALSE
            }
        }))
    })
}

fn draw_frame(
    env: &mut JNIEnv,
    time_us: jlong,
    sources: jlong,
    origin: JObject,
    capture: Option<i32>,
) -> Result<DrawnFrame, String> {
    SOURCES.with(sources, |held| {
        let origin = FileOrigin::new(&mut *env, origin);
        with_preview(|preview| preview.draw(time_us, held, &origin, capture))
    })?
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_drawGpu(
    mut env: JNIEnv,
    _this: JObject,
    time_us: jlong,
    sources: jlong,
    origin: JObject,
    hdr: jint,
    viewing: jint,
) -> jintArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let (width, height) = with_preview(|preview| Ok(preview.size))?;
        let viewing = SdrViewing::from_request(viewing).ok_or("Invalid external SDR viewing")?;
        let (fault, pixels, local_us) = draw_frame(env, time_us, sources, origin, Some(hdr))?;
        let mut frame = vec![
            i32::from(fault),
            width as i32,
            height as i32,
            local_us as i32,
            (local_us >> 32) as i32,
        ];
        if let Some(mut pixels) = pixels.filter(|_| !fault) {
            viewing.apply_argb(&mut pixels);
            frame
                .try_reserve_exact(pixels.len())
                .map_err(|error| error.to_string())?;
            frame.extend(pixels);
        }
        new_ints(env, &frame)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_updateOpenGl(
    mut env: JNIEnv,
    _this: JObject,
    width: jint,
    height: jint,
    proxies: jboolean,
    effects: jboolean,
) {
    guarded(&mut env, (), |_| {
        let size = preview_size(width, height)?;
        with_preview(|preview| preview.retune(size, proxies == JNI_TRUE, effects == JNI_TRUE))
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_closeOpenGl(
    mut env: JNIEnv,
    _this: JObject,
) {
    guarded(&mut env, (), |_| {
        PREVIEW.set(None);
        hardware::reap();
        gpu_timing::publish(FrameGpuTime::Unavailable(gpu_timing::NO_NATIVE_RENDERER));
        Ok(())
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_gradeUnavailable(
    mut env: JNIEnv,
    _this: JObject,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let clips = PREVIEW.with_borrow(|slot| {
            slot.as_ref()
                .map_or_else(Vec::new, |preview| preview.grade_unavailable.clone())
        });
        let json = serde_json::to_string(&clips).map_err(|e| e.to_string())?;
        env.new_string(json)
            .map(JString::into_raw)
            .map_err(|e| e.to_string())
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
        HDR_WINDOW.set(None);
        let transfer = HdrTransfer::from_request(hdr).ok_or("Invalid external HDR transfer")?;
        HDR_WINDOW.set(Some(HdrWindow::open(env, &surface, transfer)?));
        Ok(())
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_presentHdr(
    mut env: JNIEnv,
    _this: JObject,
    frame: JIntArray,
    viewport: JIntArray,
) -> jlong {
    guarded(&mut env, 0, |env| {
        const HEADER: usize = 5;
        let mut extent = [0; 2];
        let mut area = [0; 4];
        env.get_int_array_region(&frame, 1, &mut extent)
            .map_err(|error| error.to_string())?;
        env.get_int_array_region(&viewport, 0, &mut area)
            .map_err(|error| error.to_string())?;
        let [x, y, width, height] = area.map(|value| value.max(0) as u32);
        let viewport = Viewport {
            x,
            y,
            width,
            height,
        };
        let [width, height] = extent;
        let count = (width.max(0) as usize)
            .checked_mul(height.max(0) as usize)
            .filter(|&count| count != 0)
            .ok_or("Invalid external HDR frame dimensions")?;
        if env
            .get_array_length(&frame)
            .map_err(|error| error.to_string())? as usize
            != count + HEADER
        {
            return Err("Unexpected external HDR frame length".into());
        }
        let mut data = Vec::new();
        data.try_reserve_exact(count)
            .map_err(|error| error.to_string())?;
        data.resize(count, 0);
        env.get_int_array_region(&frame, HEADER as i32, &mut data)
            .map_err(|error| error.to_string())?;
        HDR_WINDOW.with_borrow(|slot| {
            slot.as_ref()
                .ok_or("External HDR surface is closed")?
                .present((width, height), viewport, &data)
        })?;
        Ok(monotonic_us() as jlong)
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_monitor_MonitorCore_closeHdr(
    mut env: JNIEnv,
    _this: JObject,
) {
    guarded(&mut env, (), |_| {
        HDR_WINDOW.set(None);
        Ok(())
    });
}
