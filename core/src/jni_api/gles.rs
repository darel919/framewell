use super::boundary::{guarded, read_ints, read_string};
use crate::model::Renderer;
use crate::model::{Project, Us};
use crate::render::gles::{FramePlan, frame_plan};
use crate::render::renderer::effective;
use crate::render::{gles, vulkan};
use jni::JNIEnv;
use jni::objects::{JIntArray, JObject, JString};
use jni::sys::{JNI_FALSE, JNI_TRUE, jboolean, jint, jlong, jstring};
use std::cell::RefCell;

enum Surface {
    Vulkan(Box<vulkan::Renderer>, vulkan::Window),
    Gles(Box<gles::android::Renderer>),
}

impl Surface {
    fn open(
        env: &JNIEnv,
        surface: &JObject,
        project: &Project,
        size: (usize, usize),
    ) -> Result<Self, String> {
        match effective(project.renderer).renderer {
            Renderer::Vulkan => Ok(Self::Vulkan(
                Box::new(vulkan::Renderer::open(size, false)?),
                vulkan::Window::open(env, surface, size)?,
            )),
            Renderer::OpenGlEs => Ok(Self::Gles(Box::new(gles::android::Renderer::open(
                env, surface,
            )?))),
            _ => Err("No GPU renderer selected".into()),
        }
    }
}

struct Preview {
    renderer: Surface,
    project: Project,
    size: (usize, usize),
    proxies: bool,
    effects: bool,
}

impl Preview {
    fn plan(&self, time_us: Us) -> Result<FramePlan<'_>, String> {
        frame_plan(
            &self.project,
            time_us,
            self.size,
            self.proxies,
            self.effects,
        )
    }

    fn draw(&mut self, time_us: Us, pixels: &[i32]) -> Result<bool, String> {
        let plan = frame_plan(
            &self.project,
            time_us,
            self.size,
            self.proxies,
            self.effects,
        )?;
        match &mut self.renderer {
            Surface::Gles(renderer) => renderer.draw(&plan, pixels),
            Surface::Vulkan(renderer, window) => {
                let (output, fault) = renderer.draw(&plan, pixels)?;
                window.present(self.size, output)?;
                Ok(fault)
            }
        }
    }
}

thread_local! {
    static PREVIEW: RefCell<Option<Preview>> = const { RefCell::new(None) };
}

fn with_preview<T>(run: impl FnOnce(&mut Preview) -> Result<T, String>) -> Result<T, String> {
    PREVIEW.with_borrow_mut(|slot| run(slot.as_mut().ok_or("Preview surface is closed")?))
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
) {
    guarded(&mut env, (), |env| {
        PREVIEW.set(None);
        if surface.is_null() || width <= 0 || height <= 0 {
            return Err("Invalid preview surface or size".into());
        }
        let project = read_string(env, &project)?;
        let project = serde_json::from_str(&project).map_err(|e| e.to_string())?;
        let size = (width as usize, height as usize);
        PREVIEW.set(Some(Preview {
            renderer: Surface::open(env, &surface, &project, size)?,
            project,
            size,
            proxies: proxies == JNI_TRUE,
            effects: effects == JNI_TRUE,
        }));
        Ok(())
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_openGlSources(
    mut env: JNIEnv,
    _this: JObject,
    time_us: jlong,
) -> jstring {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let json = with_preview(|preview| {
            let plan = preview.plan(time_us)?;
            serde_json::to_string(&plan.sources().collect::<Vec<_>>()).map_err(|e| e.to_string())
        })?;
        env.new_string(json)
            .map(|text| text.into_raw())
            .map_err(|error| error.to_string())
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_drawOpenGl(
    mut env: JNIEnv,
    _this: JObject,
    time_us: jlong,
    pixels: JIntArray,
) -> jboolean {
    guarded(&mut env, JNI_FALSE, |env| {
        let pixels = read_ints(env, &pixels)?;
        let fault = with_preview(|preview| preview.draw(time_us, &pixels))?;
        Ok(if fault { JNI_TRUE } else { JNI_FALSE })
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_closeOpenGl(
    mut env: JNIEnv,
    _this: JObject,
) {
    guarded(&mut env, (), |_| {
        PREVIEW.set(None);
        Ok(())
    });
}
