mod hardware;
mod output;
mod surface;

use super::boundary::{guarded, read_string};
use super::origin::FileOrigin;
use super::sources::SOURCES;
use crate::model::{Project, Us};
use crate::render::fault::{GradeStatus, Intent, Session};
use crate::render::gles::{FramePlan, frame_plan};
use crate::render::gpu_timing::{self, FrameGpuTime};
use crate::render::sources::Sources;
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{JNI_FALSE, JNI_TRUE, jboolean, jint, jlong, jstring};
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
        capture: bool,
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
        let (fault, _, _) = draw_frame(env, time_us, sources, origin, false)?;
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
    capture: bool,
) -> Result<DrawnFrame, String> {
    SOURCES.with(sources, |held| {
        let origin = FileOrigin::new(&mut *env, origin);
        with_preview(|preview| preview.draw(time_us, held, &origin, capture))
    })?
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
