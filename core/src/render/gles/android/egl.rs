use crate::monitor::HdrTransfer;
use jni::sys::{JNIEnv, jobject};
use std::ffi::{CStr, c_void};
use std::ptr::{null, null_mut};
use std::sync::Mutex;

type Handle = *mut c_void;
pub type NativeWindow = c_void;

const NONE: i32 = 0x3038;
const SURFACE_TYPE: i32 = 0x3033;
const WINDOW_BIT: i32 = 4;
const RENDERABLE_TYPE: i32 = 0x3040;
const ES3_BIT: i32 = 0x40;
const CONTEXT_VERSION: i32 = 0x3098;
const RED: i32 = 0x3024;
const GREEN: i32 = 0x3023;
const BLUE: i32 = 0x3022;
const ALPHA: i32 = 0x3021;
const WIDTH: i32 = 0x3057;
const HEIGHT: i32 = 0x3056;
const COLORSPACE: i32 = 0x309D;
const RGBA_1010102: i32 = 43;
static EGL_USERS: Mutex<usize> = Mutex::new(0);

#[link(name = "android")]
unsafe extern "C" {
    fn ANativeWindow_fromSurface(env: *mut JNIEnv, surface: jobject) -> *mut NativeWindow;
    fn ANativeWindow_getBuffersDataSpace(window: *mut NativeWindow) -> i32;
    fn ANativeWindow_getFormat(window: *mut NativeWindow) -> i32;
    fn ANativeWindow_release(window: *mut NativeWindow);
}

#[link(name = "EGL")]
unsafe extern "C" {
    fn eglGetDisplay(native: Handle) -> Handle;
    fn eglInitialize(display: Handle, major: *mut i32, minor: *mut i32) -> u32;
    fn eglChooseConfig(
        display: Handle,
        attributes: *const i32,
        config: *mut Handle,
        size: i32,
        count: *mut i32,
    ) -> u32;
    fn eglGetConfigAttrib(display: Handle, config: Handle, attr: i32, value: *mut i32) -> u32;
    fn eglQueryString(display: Handle, attr: i32) -> *const std::ffi::c_char;
    fn eglCreateContext(
        display: Handle,
        config: Handle,
        share: Handle,
        attrs: *const i32,
    ) -> Handle;
    fn eglCreatePbufferSurface(display: Handle, config: Handle, attrs: *const i32) -> Handle;
    fn eglCreateWindowSurface(
        display: Handle,
        config: Handle,
        window: *mut NativeWindow,
        attrs: *const i32,
    ) -> Handle;
    fn eglGetCurrentDisplay() -> Handle;
    fn eglGetCurrentContext() -> Handle;
    fn eglGetCurrentSurface(which: i32) -> Handle;
    fn eglMakeCurrent(display: Handle, draw: Handle, read: Handle, context: Handle) -> u32;
    fn eglQuerySurface(display: Handle, surface: Handle, attribute: i32, value: *mut i32) -> u32;
    fn eglSwapInterval(display: Handle, interval: i32) -> u32;
    fn eglSwapBuffers(display: Handle, surface: Handle) -> u32;
    fn eglDestroySurface(display: Handle, surface: Handle) -> u32;
    fn eglDestroyContext(display: Handle, context: Handle) -> u32;
    fn eglTerminate(display: Handle) -> u32;
    fn eglGetProcAddress(name: *const std::ffi::c_char) -> *const c_void;
    fn eglGetError() -> i32;
}

pub struct Window {
    display: Handle,
    context: Handle,
    surface: Handle,
    native: *mut NativeWindow,
}

impl Window {
    pub fn open(env: &jni::JNIEnv, surface: &jni::objects::JObject) -> Result<Self, String> {
        let native = unsafe { ANativeWindow_fromSurface(env.get_raw(), surface.as_raw()) };
        Self::acquire(native, false)
    }

    pub fn hdr(
        env: &jni::JNIEnv,
        surface: &jni::objects::JObject,
        transfer: HdrTransfer,
    ) -> Result<Self, String> {
        let native = unsafe { ANativeWindow_fromSurface(env.get_raw(), surface.as_raw()) };
        if native.is_null() {
            return Err(
                "renderer.unavailable: Could not acquire the external presentation surface".into(),
            );
        }
        Self::initialize(native, false, None, Some(transfer), null_mut())
    }

    pub fn acquire(native: *mut NativeWindow, recordable: bool) -> Result<Self, String> {
        if native.is_null() {
            return Err(
                "renderer.unavailable: Could not acquire the Android preview surface".into(),
            );
        }
        Self::initialize(native, recordable, None, None, null_mut())
    }

    pub fn offscreen(size: (usize, usize)) -> Result<Self, String> {
        Self::initialize(null_mut(), false, Some(size), None, null_mut())
    }

    pub(super) fn share_context(&self) -> Result<ShareContext, String> {
        let display = retain_display()?;
        let mut share = ShareContext {
            display: display as usize,
            context: 0,
            surface: 0,
            cleanup: Mutex::new(()),
        };
        let config = choose_config(display, false, false, false)?;
        let attrs = [CONTEXT_VERSION, 3, NONE];
        let context = unsafe { eglCreateContext(display, config, self.context, attrs.as_ptr()) };
        if context.is_null() {
            return Err(error("create preview share context"));
        }
        share.context = context as usize;
        let attrs = [WIDTH, 1, HEIGHT, 1, NONE];
        let surface = unsafe { eglCreatePbufferSurface(display, config, attrs.as_ptr()) };
        if surface.is_null() {
            return Err(error("create preview share surface"));
        }
        share.surface = surface as usize;
        Ok(share)
    }

    pub(super) fn open_shared(
        env: &jni::JNIEnv,
        surface: &jni::objects::JObject,
        hdr: Option<HdrTransfer>,
        share: &ShareContext,
    ) -> Result<Self, String> {
        let native = unsafe { ANativeWindow_fromSurface(env.get_raw(), surface.as_raw()) };
        if native.is_null() {
            return Err(
                "renderer.unavailable: Could not acquire the external presentation surface".into(),
            );
        }
        Self::initialize(native, false, None, hdr, share.context as Handle)
    }

    fn initialize(
        native: *mut NativeWindow,
        recordable: bool,
        size: Option<(usize, usize)>,
        hdr: Option<HdrTransfer>,
        share: Handle,
    ) -> Result<Self, String> {
        let mut window = Self {
            native,
            display: null_mut(),
            context: null_mut(),
            surface: null_mut(),
        };
        window.display = retain_display()?;
        window.connect(recordable, size, hdr, share)?;
        Ok(window)
    }

    fn connect(
        &mut self,
        recordable: bool,
        size: Option<(usize, usize)>,
        hdr: Option<HdrTransfer>,
        share: Handle,
    ) -> Result<(), String> {
        if let Some(transfer) = hdr {
            self.check_extension(transfer)?;
        }
        let config = choose_config(
            self.display,
            !self.native.is_null(),
            recordable,
            hdr.is_some(),
        )?;
        let attrs = [CONTEXT_VERSION, 3, NONE];
        unsafe {
            self.context = eglCreateContext(self.display, config, share, attrs.as_ptr());
            if self.context.is_null() {
                return Err(error("create OpenGL ES 3 context"));
            }
            self.surface = match size {
                Some((width, height)) => {
                    let attrs = [WIDTH, width as i32, HEIGHT, height as i32, NONE];
                    eglCreatePbufferSurface(self.display, config, attrs.as_ptr())
                }
                None => {
                    let hdr_attributes = [COLORSPACE, hdr.map_or(NONE, egl_colourspace), NONE];
                    let attrs = hdr.map_or(null(), |_| hdr_attributes.as_ptr());
                    eglCreateWindowSurface(self.display, config, self.native, attrs)
                }
            };
            if self.surface.is_null() {
                return Err(error("create window surface"));
            }
            if eglMakeCurrent(self.display, self.surface, self.surface, self.context) == 0 {
                return Err(error("bind window surface"));
            }
        }
        Ok(())
    }

    fn check_extension(&self, transfer: HdrTransfer) -> Result<(), String> {
        const EXTENSIONS: i32 = 0x3055;
        let name: &[u8] = match transfer {
            HdrTransfer::Pq => b"EGL_EXT_gl_colorspace_bt2020_pq",
            HdrTransfer::Hlg => b"EGL_EXT_gl_colorspace_bt2020_hlg",
        };
        let extensions = unsafe { eglQueryString(self.display, EXTENSIONS) };
        if extensions.is_null()
            || !unsafe { CStr::from_ptr(extensions) }
                .to_bytes()
                .split(|&byte| byte == b' ')
                .any(|extension| extension == name)
        {
            return Err("renderer.hdr: EGL does not support the requested HDR colorspace".into());
        }
        Ok(())
    }

    pub fn confirm_hdr(&self, transfer: HdrTransfer) -> Result<(), String> {
        let mut value = 0;
        let dataspace = transfer.dataspace();
        let exact = unsafe {
            eglQuerySurface(self.display, self.surface, COLORSPACE, &mut value) != 0
                && value == egl_colourspace(transfer)
                && ANativeWindow_getFormat(self.native) == RGBA_1010102
                && ANativeWindow_getBuffersDataSpace(self.native) == dataspace
        };
        if !exact {
            return Err(
                "renderer.hdr: External surface did not confirm the requested HDR dataspace and depth".into(),
            );
        }
        Ok(())
    }

    pub fn size(&self) -> Result<(i32, i32), String> {
        let mut width = 0;
        let mut height = 0;
        unsafe {
            if eglQuerySurface(self.display, self.surface, WIDTH, &mut width) == 0
                || eglQuerySurface(self.display, self.surface, HEIGHT, &mut height) == 0
            {
                return Err(error("query window dimensions"));
            }
        }
        Ok((width, height))
    }

    pub fn timestamp(&self, time_us: i64) -> Result<(), String> {
        if !self.stamp(time_us)? {
            return Err("renderer.unavailable: EGL presentation timestamps are unavailable".into());
        }
        Ok(())
    }

    pub fn present_at(&self, time_us: i64) -> Result<(), String> {
        self.stamp(time_us).map(|_| ())?;
        self.present()
    }

    fn stamp(&self, time_us: i64) -> Result<bool, String> {
        if time_us < 0 {
            return Err("renderer.invalid: EGL presentation timestamp is negative".into());
        }
        type Stamp = unsafe extern "C" fn(Handle, Handle, i64) -> u32;
        let address = unsafe { eglGetProcAddress(c"eglPresentationTimeANDROID".as_ptr()) };
        if address.is_null() {
            return Ok(false);
        }
        let nanos = time_us
            .checked_mul(1_000)
            .ok_or("renderer.invalid: EGL presentation timestamp is out of range")?;
        let stamp = unsafe { std::mem::transmute::<*const c_void, Stamp>(address) };
        if unsafe { stamp(self.display, self.surface, nanos) } == 0 {
            return Ok(false);
        }
        Ok(true)
    }

    pub fn sync_to_display(&self) {
        let _ = unsafe { eglSwapInterval(self.display, 1) };
    }

    pub fn present(&self) -> Result<(), String> {
        if unsafe { eglSwapBuffers(self.display, self.surface) } == 0 {
            return Err(error("present preview"));
        }
        Ok(())
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            if !self.display.is_null() {
                eglMakeCurrent(self.display, null_mut(), null_mut(), null_mut());
                if !self.surface.is_null() {
                    eglDestroySurface(self.display, self.surface);
                }
                if !self.context.is_null() {
                    eglDestroyContext(self.display, self.context);
                }
                release_display(self.display);
            }
            if !self.native.is_null() {
                ANativeWindow_release(self.native);
            }
        }
    }
}

fn choose_config(
    display: Handle,
    window: bool,
    recordable: bool,
    hdr: bool,
) -> Result<Handle, String> {
    let attrs = [
        SURFACE_TYPE,
        if window { WINDOW_BIT } else { 1 },
        RENDERABLE_TYPE,
        ES3_BIT,
        RED,
        if hdr { 10 } else { 8 },
        GREEN,
        if hdr { 10 } else { 8 },
        BLUE,
        if hdr { 10 } else { 8 },
        ALPHA,
        if hdr { 2 } else { 8 },
        if recordable { 0x3142 } else { NONE },
        1,
        NONE,
    ];
    let mut count = 0;
    let ok = unsafe { eglChooseConfig(display, attrs.as_ptr(), null_mut(), 0, &mut count) };
    if ok == 0 || !(1..=65536).contains(&count) {
        return Err(error("find window pixel configurations"));
    }
    let mut configs = vec![null_mut(); if hdr { count as usize } else { 1 }];
    let ok = unsafe {
        eglChooseConfig(
            display,
            attrs.as_ptr(),
            configs.as_mut_ptr(),
            configs.len() as i32,
            &mut count,
        )
    };
    if ok == 0 {
        return Err(error("choose window pixel configuration"));
    }
    configs
        .into_iter()
        .take(count.max(0) as usize)
        .find(|&config| !config.is_null() && (!hdr || is_rgb10(display, config)))
        .ok_or_else(|| "renderer.unavailable: No matching window pixel configuration".into())
}

fn is_rgb10(display: Handle, config: Handle) -> bool {
    const NATIVE_VISUAL_ID: i32 = 0x302E;
    [
        (RED, 10),
        (GREEN, 10),
        (BLUE, 10),
        (ALPHA, 2),
        (NATIVE_VISUAL_ID, RGBA_1010102),
    ]
    .into_iter()
    .all(|(attribute, expected)| {
        let mut value = 0;
        let ok = unsafe { eglGetConfigAttrib(display, config, attribute, &mut value) };
        ok != 0 && value == expected
    })
}

fn retain_display() -> Result<Handle, String> {
    let mut users = EGL_USERS
        .lock()
        .map_err(|_| "renderer.unavailable: EGL display is unavailable")?;
    let display = unsafe { eglGetDisplay(null_mut()) };
    if display.is_null()
        || (*users == 0 && unsafe { eglInitialize(display, null_mut(), null_mut()) } == 0)
    {
        return Err(error("initialize display"));
    }
    *users += 1;
    Ok(display)
}

fn release_display(display: Handle) {
    if let Ok(mut users) = EGL_USERS.lock() {
        *users = users.saturating_sub(1);
        if *users == 0 {
            unsafe { eglTerminate(display) };
        }
    }
}

fn egl_colourspace(transfer: HdrTransfer) -> i32 {
    match transfer {
        HdrTransfer::Pq => 0x3340,
        HdrTransfer::Hlg => 0x3540,
    }
}

pub(super) fn error(action: &str) -> String {
    format!("renderer.failed: Could not {action} (EGL {:#x})", unsafe {
        eglGetError()
    })
}

pub fn proc_address(name: &CStr) -> *const c_void {
    unsafe { eglGetProcAddress(name.as_ptr()) }
}

pub(super) struct ShareContext {
    pub(super) display: usize,
    context: usize,
    surface: usize,
    cleanup: Mutex<()>,
}

impl ShareContext {
    pub(super) fn delete_texture(&self, name: u32) {
        let _cleanup = self
            .cleanup
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let display = self.display as Handle;
        let surface = self.surface as Handle;
        unsafe {
            let previous = eglGetCurrentDisplay();
            let draw = eglGetCurrentSurface(0x3059);
            let read = eglGetCurrentSurface(0x305A);
            let context = eglGetCurrentContext();
            if eglMakeCurrent(display, surface, surface, self.context as Handle) == 0 {
                crate::trace::present_fallback(&error("bind preview share surface for cleanup"));
                return;
            }
            super::gl::glDeleteTextures(1, &name);
            super::gl::glFlush();
            let restore = if previous.is_null() {
                display
            } else {
                previous
            };
            if eglMakeCurrent(restore, draw, read, context) == 0 {
                eglMakeCurrent(display, null_mut(), null_mut(), null_mut());
                crate::trace::present_fallback(&error("restore EGL context after preview cleanup"));
            }
        }
    }
}

impl Drop for ShareContext {
    fn drop(&mut self) {
        let display = self.display as Handle;
        unsafe {
            if self.surface != 0 {
                eglDestroySurface(display, self.surface as Handle);
            }
            if self.context != 0 {
                eglDestroyContext(display, self.context as Handle);
            }
        }
        release_display(display);
    }
}
