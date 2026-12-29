use std::ffi::{c_char, c_void};

pub const DITHER: u32 = 0x0BD0;
pub const READ_FRAMEBUFFER: u32 = 0x8CA8;
pub const DRAW_FRAMEBUFFER: u32 = 0x8CA9;
pub const COLOR_BUFFER_BIT: u32 = 0x4000;
pub const FRAMEBUFFER: u32 = 0x8D40;
pub const PIXEL_PACK_BUFFER: u32 = 0x88EB;
pub const STREAM_READ: u32 = 0x88E1;
pub const MAP_READ_BIT: u32 = 0x0001;
pub const SYNC_GPU_COMMANDS_COMPLETE: u32 = 0x9117;
pub const ALREADY_SIGNALED: u32 = 0x911A;
pub const TIMEOUT_EXPIRED: u32 = 0x911B;
pub const CONDITION_SATISFIED: u32 = 0x911C;
pub const WAIT_FAILED: u32 = 0x911D;
pub const FRAMEBUFFER_COMPLETE: u32 = 0x8CD5;
pub const COLOR_ATTACHMENT0: u32 = 0x8CE0;
pub const COLOR: u32 = 0x1800;
pub const TEXTURE_2D: u32 = 0x0DE1;
pub const TEXTURE_3D: u32 = 0x806F;
pub const MAX_3D_TEXTURE_SIZE: u32 = 0x8073;
pub const TEXTURE0: u32 = 0x84C0;
pub const MIN_FILTER: u32 = 0x2801;
pub const MAG_FILTER: u32 = 0x2800;
pub const NEAREST: i32 = 0x2600;
pub const RGBA32F: i32 = 0x8814;
pub const RGBA32UI: i32 = 0x8D70;
pub const RGBA_INTEGER: u32 = 0x8D99;
pub const RGBA8: i32 = 0x8058;
pub const RGB8: i32 = 0x8051;
pub const R32F: i32 = 0x822E;
pub const RGB32F: i32 = 0x8815;
pub const RED: u32 = 0x1903;
pub const RGB: u32 = 0x1907;
pub const RGBA: u32 = 0x1908;
pub const FLOAT: u32 = 0x1406;
pub const UNSIGNED_INT: u32 = 0x1405;
pub const UNSIGNED_BYTE: u32 = 0x1401;
pub const TRIANGLES: u32 = 4;
pub const VERTEX_SHADER: u32 = 0x8B31;
pub const FRAGMENT_SHADER: u32 = 0x8B30;
pub const COMPILE_STATUS: u32 = 0x8B81;
pub const LINK_STATUS: u32 = 0x8B82;

#[link(name = "GLESv3")]
unsafe extern "C" {
    pub fn glReadPixels(x: i32, y: i32, w: i32, h: i32, format: u32, ty: u32, data: *mut c_void);
    pub fn glGenBuffers(count: i32, names: *mut u32);
    pub fn glDeleteBuffers(count: i32, names: *const u32);
    pub fn glBindBuffer(target: u32, name: u32);
    pub fn glBufferData(target: u32, size: isize, data: *const c_void, usage: u32);
    pub fn glMapBufferRange(target: u32, offset: isize, length: isize, access: u32) -> *mut c_void;
    pub fn glUnmapBuffer(target: u32) -> u8;
    pub fn glFenceSync(condition: u32, flags: u32) -> *mut c_void;
    pub fn glClientWaitSync(sync: *mut c_void, flags: u32, timeout: u64) -> u32;
    pub fn glDeleteSync(sync: *mut c_void);
    pub fn glFlush();
    pub fn glBlitFramebuffer(
        sx0: i32,
        sy0: i32,
        sx1: i32,
        sy1: i32,
        dx0: i32,
        dy0: i32,
        dx1: i32,
        dy1: i32,
        mask: u32,
        filter: u32,
    );
    pub fn glFinish();
    pub fn glDisable(capability: u32);
    pub fn glEnable(capability: u32);
    pub fn glPixelStorei(name: u32, value: i32);
    pub fn glClearBufferfv(buffer: u32, draw_buffer: i32, value: *const f32);
    pub fn glGetError() -> u32;
    pub fn glGenTextures(count: i32, names: *mut u32);
    pub fn glDeleteTextures(count: i32, names: *const u32);
    pub fn glActiveTexture(unit: u32);
    pub fn glBindTexture(target: u32, name: u32);
    pub fn glTexParameteri(target: u32, param: u32, value: i32);
    pub fn glTexImage2D(
        target: u32,
        level: i32,
        internal_format: i32,
        width: i32,
        height: i32,
        border: i32,
        format: u32,
        pixel_type: u32,
        data: *const c_void,
    );
    pub fn glTexImage3D(
        target: u32,
        level: i32,
        internal_format: i32,
        width: i32,
        height: i32,
        depth: i32,
        border: i32,
        format: u32,
        pixel_type: u32,
        data: *const c_void,
    );
    pub fn glTexSubImage2D(
        target: u32,
        level: i32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        format: u32,
        pixel_type: u32,
        data: *const c_void,
    );
    pub fn glDeleteFramebuffers(count: i32, names: *const u32);
    pub fn glGenFramebuffers(count: i32, names: *mut u32);
    pub fn glBindFramebuffer(target: u32, name: u32);
    pub fn glFramebufferTexture2D(
        target: u32,
        attachment: u32,
        texture_target: u32,
        name: u32,
        level: i32,
    );
    pub fn glCheckFramebufferStatus(target: u32) -> u32;
    pub fn glClearBufferuiv(buffer: u32, draw_buffer: i32, value: *const u32);
    pub fn glCreateShader(kind: u32) -> u32;
    pub fn glShaderSource(shader: u32, count: i32, text: *const *const c_char, len: *const i32);
    pub fn glCompileShader(shader: u32);
    pub fn glGetShaderiv(shader: u32, param: u32, out: *mut i32);
    pub fn glGetShaderInfoLog(shader: u32, size: i32, len: *mut i32, text: *mut c_char);
    pub fn glDeleteShader(shader: u32);
    pub fn glCreateProgram() -> u32;
    pub fn glAttachShader(program: u32, shader: u32);
    pub fn glLinkProgram(program: u32);
    pub fn glGetProgramiv(program: u32, param: u32, out: *mut i32);
    pub fn glGetProgramInfoLog(program: u32, size: i32, len: *mut i32, text: *mut c_char);
    pub fn glDeleteProgram(program: u32);
    pub fn glUseProgram(program: u32);
    pub fn glGetUniformLocation(program: u32, name: *const c_char) -> i32;
    pub fn glUniform1i(location: i32, value: i32);
    pub fn glUniform1f(location: i32, value: f32);
    pub fn glUniform2fv(location: i32, count: i32, value: *const f32);
    pub fn glUniform3fv(location: i32, count: i32, value: *const f32);
    pub fn glUniform4fv(location: i32, count: i32, value: *const f32);
    pub fn glViewport(x: i32, y: i32, width: i32, height: i32);
    pub fn glDrawArrays(mode: u32, start: i32, count: i32);
    pub fn glGetString(name: u32) -> *const c_char;
    pub fn glGetIntegerv(name: u32, data: *mut i32);
    pub fn glGenQueries(count: i32, ids: *mut u32);
    pub fn glDeleteQueries(count: i32, ids: *const u32);
    pub fn glBeginQuery(target: u32, id: u32);
    pub fn glEndQuery(target: u32);
    pub fn glGetQueryObjectuiv(id: u32, name: u32, params: *mut u32);
}

pub fn check(action: &str) -> Result<(), String> {
    let code = unsafe { glGetError() };
    if code == 0 {
        return Ok(());
    }
    for _ in 0..8 {
        if unsafe { glGetError() } == 0 {
            break;
        }
    }
    Err(format!(
        "renderer.failed: Could not {action} (OpenGL ES {code:#x})"
    ))
}
