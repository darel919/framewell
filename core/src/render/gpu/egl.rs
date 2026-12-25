//! Offscreen OpenGL ES 2.0 context through EGL. libEGL is loaded at run time, so the
//! crate builds and links on hosts without it. Android has libEGL. Linux CI may not.

use khronos_egl as egl;
use std::ffi::c_void;
use std::fmt;

type Instance = egl::DynamicInstance<egl::EGL1_4>;

/// `EGL_PLATFORM_SURFACELESS_MESA`, used on Linux hosts without a window system.
const PLATFORM_SURFACELESS_MESA: egl::Enum = 0x31DD;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EglError {
    Unavailable(String),
    Setup(&'static str, String),
}

impl fmt::Display for EglError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(detail) => write!(formatter, "EGL is not available: {detail}"),
            Self::Setup(step, detail) => write!(formatter, "EGL {step} failed: {detail}"),
        }
    }
}

impl std::error::Error for EglError {}

pub struct EglContext {
    instance: Instance,
    display: egl::Display,
    context: egl::Context,
    pbuffer: Option<egl::Surface>,
}

impl EglContext {
    /// Creates a GLES 2 context with no surface, bound to the calling thread.
    pub fn surfaceless() -> Result<Self, EglError> {
        let instance = unsafe { Instance::load_required() }
            .map_err(|error| EglError::Unavailable(error.to_string()))?;
        let display = Self::display(&instance)?;
        instance
            .initialize(display)
            .map_err(|error| EglError::Setup("initialize", error.to_string()))?;
        instance
            .bind_api(egl::OPENGL_ES_API)
            .map_err(|error| EglError::Setup("bind_api", error.to_string()))?;
        let attributes = [
            egl::SURFACE_TYPE,
            egl::PBUFFER_BIT,
            egl::RENDERABLE_TYPE,
            egl::OPENGL_ES2_BIT,
            egl::NONE,
        ];
        let config = instance
            .choose_first_config(display, &attributes)
            .map_err(|error| EglError::Setup("choose_config", error.to_string()))?
            .ok_or_else(|| {
                EglError::Setup("choose_config", "no GLES 2 pbuffer config".to_owned())
            })?;
        let context_attributes = [egl::CONTEXT_CLIENT_VERSION, 2, egl::NONE];
        let context = instance
            .create_context(display, config, None, &context_attributes)
            .map_err(|error| EglError::Setup("create_context", error.to_string()))?;
        // Surfaceless is preferred. Android and some drivers only allow a 1x1 pbuffer.
        let pbuffer = match instance.make_current(display, None, None, Some(context)) {
            Ok(()) => None,
            Err(surfaceless_error) => {
                let size = [egl::WIDTH, 1, egl::HEIGHT, 1, egl::NONE];
                let surface = instance
                    .create_pbuffer_surface(display, config, &size)
                    .map_err(|error| {
                        EglError::Setup(
                            "make_current",
                            format!("surfaceless: {surfaceless_error}; pbuffer: {error}"),
                        )
                    })?;
                instance
                    .make_current(display, Some(surface), Some(surface), Some(context))
                    .map_err(|error| EglError::Setup("make_current", error.to_string()))?;
                Some(surface)
            }
        };
        Ok(Self {
            instance,
            display,
            context,
            pbuffer,
        })
    }

    fn display(instance: &Instance) -> Result<egl::Display, EglError> {
        let mesa = instance.get_proc_address("eglGetPlatformDisplayEXT");
        if let Some(function) = mesa {
            type GetPlatformDisplay = unsafe extern "system" fn(
                egl::Enum,
                *mut c_void,
                *const egl::Int,
            ) -> egl::EGLDisplay;
            let get: GetPlatformDisplay = unsafe { std::mem::transmute(function) };
            let raw = unsafe {
                get(
                    PLATFORM_SURFACELESS_MESA,
                    egl::DEFAULT_DISPLAY,
                    std::ptr::null(),
                )
            };
            if !raw.is_null() {
                return Ok(unsafe { egl::Display::from_ptr(raw) });
            }
        }
        unsafe { instance.get_display(egl::DEFAULT_DISPLAY) }
            .ok_or_else(|| EglError::Unavailable("no default EGL display".to_owned()))
    }

    /// Binds the context to the calling thread. EGL allows one thread at a time, so callers
    /// bind again before they draw.
    pub fn make_current(&self) -> Result<(), EglError> {
        self.instance
            .make_current(self.display, self.pbuffer, self.pbuffer, Some(self.context))
            .map_err(|error| EglError::Setup("make_current", error.to_string()))
    }

    /// Resolves a GL entry point. Used to build the `glow` loader.
    pub fn proc_address(&self, name: &str) -> *const c_void {
        self.instance
            .get_proc_address(name)
            .map_or(std::ptr::null(), |function| function as *const c_void)
    }
}

impl Drop for EglContext {
    fn drop(&mut self) {
        let _ = self.instance.make_current(self.display, None, None, None);
        let _ = self.instance.destroy_context(self.display, self.context);
        if let Some(surface) = self.pbuffer {
            let _ = self.instance.destroy_surface(self.display, surface);
        }
        let _ = self.instance.terminate(self.display);
    }
}
