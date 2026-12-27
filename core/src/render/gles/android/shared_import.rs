use super::egl::proc_address;
use super::gl::*;
use crate::render::vulkan::shared::Export;
use std::ffi::{CStr, c_void};
use std::os::fd::{AsRawFd, IntoRawFd};
use std::ptr::null;

const PIXEL_UNPACK_BUFFER: u32 = 0x88EC;
const OPAQUE_FD: u32 = 0x9586;
type Create = unsafe extern "C" fn(i32, *mut u32);
type Delete = unsafe extern "C" fn(i32, *const u32);
type ImportMemory = unsafe extern "C" fn(u32, u64, u32, i32);
type ImportSemaphore = unsafe extern "C" fn(u32, u32, i32);
type Storage = unsafe extern "C" fn(u32, isize, u32, u64);
type Wait = unsafe extern "C" fn(u32, u32, *const u32, u32, *const u32, *const u32);
type Parameter = unsafe extern "C" fn(u32, u32, *const i32);
type Uuid = unsafe extern "C" fn(u32, *mut u8);
type IndexedUuid = unsafe extern "C" fn(u32, u32, *mut u8);

pub(super) struct Api {
    create_memory: Create,
    delete_memory: Delete,
    import_memory: ImportMemory,
    parameter: Parameter,
    storage: Storage,
    create_semaphore: Create,
    delete_semaphore: Delete,
    import_semaphore: ImportSemaphore,
    wait: Wait,
}

macro_rules! load {
    ($name:literal, $ty:ty) => {{
        let address = proc_address($name);
        if address.is_null() {
            return Err(
                "renderer.unavailable: OpenGL external Program memory entry point is unavailable"
                    .into(),
            );
        }
        unsafe { std::mem::transmute::<*const c_void, $ty>(address) }
    }};
}

impl Api {
    pub fn load(device: [u8; 16], driver: [u8; 16]) -> Result<Self, String> {
        let extensions = unsafe { glGetString(0x1F03) };
        if extensions.is_null() {
            return Err("renderer.missing: Missing OpenGL extensions".into());
        }
        let extensions = unsafe { CStr::from_ptr(extensions) }.to_string_lossy();
        for required in ["GL_EXT_memory_object_fd", "GL_EXT_semaphore_fd"] {
            if !extensions.split_whitespace().any(|name| name == required) {
                return Err(format!(
                    "renderer.fallback: Shared Vulkan Program needs {required}; using float32 copy"
                ));
            }
        }
        let uuid = load!(c"glGetUnsignedBytevEXT", Uuid);
        let indexed_uuid = load!(c"glGetUnsignedBytei_vEXT", IndexedUuid);
        let mut count = 0;
        let mut observed_driver = [0; 16];
        unsafe {
            glGetIntegerv(0x9596, &mut count);
            uuid(0x9598, observed_driver.as_mut_ptr());
        }
        let matches = (1..=16).contains(&count)
            && (0..count).any(|index| {
                let mut observed = [0; 16];
                unsafe {
                    indexed_uuid(0x9597, index as u32, observed.as_mut_ptr());
                }
                observed == device && observed != [0; 16]
            });
        check("query shared Program device identity")?;
        if !matches || observed_driver != driver || driver == [0; 16] {
            return Err(
                "renderer.fallback: Vulkan and OpenGL Program devices or drivers differ; using float32 copy".into(),
            );
        }
        Ok(Self {
            create_memory: load!(c"glCreateMemoryObjectsEXT", Create),
            delete_memory: load!(c"glDeleteMemoryObjectsEXT", Delete),
            import_memory: load!(c"glImportMemoryFdEXT", ImportMemory),
            parameter: load!(c"glMemoryObjectParameterivEXT", Parameter),
            storage: load!(c"glBufferStorageMemEXT", Storage),
            create_semaphore: load!(c"glGenSemaphoresEXT", Create),
            delete_semaphore: load!(c"glDeleteSemaphoresEXT", Delete),
            import_semaphore: load!(c"glImportSemaphoreFdEXT", ImportSemaphore),
            wait: load!(c"glWaitSemaphoreEXT", Wait),
        })
    }

    pub fn copy(
        &self,
        frame: &Export<'_>,
        texture: u32,
        size: (usize, usize),
    ) -> Result<(), String> {
        let memory_fd = frame.memory_fd()?;
        let semaphore_fd = frame.semaphore_fd()?;
        let mut objects = Objects {
            api: self,
            memory: 0,
            buffer: 0,
            semaphore: 0,
        };
        unsafe {
            (self.create_memory)(1, &mut objects.memory);
            (self.parameter)(objects.memory, 0x9581, &1);
        }
        check("create external Program memory")?;
        unsafe {
            (self.import_memory)(
                objects.memory,
                frame.allocation,
                OPAQUE_FD,
                memory_fd.as_raw_fd(),
            );
        }
        check("import Vulkan Program memory")?;
        let _ = memory_fd.into_raw_fd();
        unsafe {
            glGenBuffers(1, &mut objects.buffer);
            glBindBuffer(PIXEL_UNPACK_BUFFER, objects.buffer);
            (self.storage)(PIXEL_UNPACK_BUFFER, frame.bytes as isize, objects.memory, 0);
            (self.create_semaphore)(1, &mut objects.semaphore);
        }
        check("create external Program unpack buffer and semaphore")?;
        unsafe {
            (self.import_semaphore)(objects.semaphore, OPAQUE_FD, semaphore_fd.as_raw_fd());
        }
        check("import Vulkan Program semaphore")?;
        let _ = semaphore_fd.into_raw_fd();
        unsafe {
            (self.wait)(objects.semaphore, 1, &objects.buffer, 0, null(), null());
            glActiveTexture(TEXTURE0);
            glBindTexture(TEXTURE_2D, texture);
            glPixelStorei(0x0CF5, 4);
            glTexSubImage2D(
                TEXTURE_2D,
                0,
                0,
                0,
                size.0 as i32,
                size.1 as i32,
                RGBA_INTEGER,
                UNSIGNED_INT,
                null(),
            );
        }
        check("copy GPU Program into shared texture")
    }
}

struct Objects<'a> {
    api: &'a Api,
    memory: u32,
    buffer: u32,
    semaphore: u32,
}

impl Drop for Objects<'_> {
    fn drop(&mut self) {
        unsafe {
            glBindBuffer(PIXEL_UNPACK_BUFFER, 0);
            glDeleteBuffers(1, &self.buffer);
            (self.api.delete_semaphore)(1, &self.semaphore);
            (self.api.delete_memory)(1, &self.memory);
        }
    }
}
