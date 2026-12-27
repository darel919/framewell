use super::gl::*;
use super::uniforms::Uniforms;
use crate::render::gles::shaders::{Shader, VERTEX, fragment};
use std::collections::HashMap;
use std::ffi::{CStr, c_char};

#[derive(Default)]
pub struct Programs(HashMap<Shader, Program>);

impl Programs {
    pub fn bind(&mut self, shader: Shader) -> Result<&Program, String> {
        let program = match self.0.entry(shader) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(Program::link(&fragment(shader))?)
            }
        };
        program.use_program();
        program.integer(c"previous", 0);
        program.integer(c"referenceImage", 1);
        program.integer(c"asset", 2);
        Ok(program)
    }
}

pub struct Program(u32);

impl Program {
    pub(super) fn link(body: &str) -> Result<Self, String> {
        let vertex = Compiled::new(VERTEX_SHADER, VERTEX)?;
        let fragment = Compiled::new(FRAGMENT_SHADER, body)?;
        let program = Self(unsafe { glCreateProgram() });
        let mut status = 0;
        unsafe {
            glAttachShader(program.0, vertex.0);
            glAttachShader(program.0, fragment.0);
            glLinkProgram(program.0);
            glGetProgramiv(program.0, LINK_STATUS, &mut status);
        }
        if status == 0 {
            return Err(log(program.0, glGetProgramInfoLog));
        }
        Ok(program)
    }

    pub(super) fn use_program(&self) {
        unsafe { glUseProgram(self.0) };
    }

    fn location(&self, name: &CStr) -> i32 {
        unsafe { glGetUniformLocation(self.0, name.as_ptr()) }
    }

    pub fn draw(&self) -> Result<(), String> {
        unsafe { glDrawArrays(TRIANGLES, 0, 3) };
        check("draw preview pass")
    }
}

impl Uniforms for Program {
    fn integer(&self, name: &CStr, value: i32) {
        unsafe { glUniform1i(self.location(name), value) }
    }

    fn scalar(&self, name: &CStr, value: f32) {
        unsafe { glUniform1f(self.location(name), value) }
    }

    fn pair(&self, name: &CStr, value: [f32; 2]) {
        unsafe { glUniform2fv(self.location(name), 1, value.as_ptr()) }
    }

    fn triple(&self, name: &CStr, value: [f32; 3]) {
        unsafe { glUniform3fv(self.location(name), 1, value.as_ptr()) }
    }

    fn quad(&self, name: &CStr, value: [f32; 4]) {
        unsafe { glUniform4fv(self.location(name), 1, value.as_ptr()) }
    }

    fn offsets(&self, values: [f32; 9]) {
        unsafe { glUniform3fv(self.location(c"offsets[0]"), 3, values.as_ptr()) }
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        unsafe { glDeleteProgram(self.0) }
    }
}

struct Compiled(u32);

impl Compiled {
    fn new(kind: u32, text: &str) -> Result<Self, String> {
        let shader = Self(unsafe { glCreateShader(kind) });
        let mut status = 0;
        unsafe {
            glShaderSource(shader.0, 1, &text.as_ptr().cast(), &(text.len() as i32));
            glCompileShader(shader.0);
            glGetShaderiv(shader.0, COMPILE_STATUS, &mut status);
        }
        if status == 0 {
            return Err(log(shader.0, glGetShaderInfoLog));
        }
        Ok(shader)
    }
}

impl Drop for Compiled {
    fn drop(&mut self) {
        unsafe { glDeleteShader(self.0) }
    }
}

fn log(id: u32, read: unsafe extern "C" fn(u32, i32, *mut i32, *mut c_char)) -> String {
    let mut bytes = [0_u8; 2048];
    let mut length = 0;
    unsafe {
        read(
            id,
            bytes.len() as i32,
            &mut length,
            bytes.as_mut_ptr().cast(),
        )
    };
    format!(
        "renderer.failed: OpenGL ES shader failed: {}",
        String::from_utf8_lossy(&bytes[..length as usize])
    )
}
