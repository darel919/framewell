use super::egl::{ShareContext, Window};
use super::egl_fence::{SyncApi, SyncFence};
use super::external_window;
use super::gl::*;
use super::monitor::{Capture, monotonic_us, viewport};
use super::program::Program;
use super::texture::{Targets, Texture};
use super::uniforms::Uniforms;
use crate::compositor::Domain;
use crate::monitor::memory::SHARED_PROGRAM_SLOTS;
use crate::monitor::{HdrTransfer, SdrViewing, Viewport};
use crate::monitor::{loan::Slot, mailbox::Latest};
use crate::render::fault::Intent;
use jni::JNIEnv;
use jni::objects::JObject;
use std::ptr::null;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

const SLOTS: usize = SHARED_PROGRAM_SLOTS as usize;
const FENCE_WAIT_NS: u64 = 12_000_000;
static NEXT_FRAME: AtomicU64 = AtomicU64::new(1);
static PENDING: Mutex<Latest<SharedFrame>> = Mutex::new(Latest::new());

struct Group {
    context: ShareContext,
    sync: SyncApi,
    slots: [Slot<u32>; SLOTS],
}

pub(super) struct Producer {
    group: Arc<Group>,
    framebuffer: u32,
    textures: [Option<(u32, (usize, usize))>; SLOTS],
    copy_fences: [Option<Arc<SyncFence>>; SLOTS],
}

impl Producer {
    pub fn new(window: &Window) -> Result<Self, String> {
        let group = Arc::new(Group {
            context: window.share_context()?,
            sync: SyncApi::load()?,
            slots: Default::default(),
        });
        let mut framebuffer = 0;
        unsafe { glGenFramebuffers(1, &mut framebuffer) };
        let producer = Self {
            group,
            framebuffer,
            textures: [None; SLOTS],
            copy_fences: std::array::from_fn(|_| None),
        };
        check("create shared Program framebuffer")?;
        Ok(producer)
    }

    pub fn publish(
        &mut self,
        targets: &Targets,
        index: usize,
        size: (usize, usize),
        domain: Domain,
    ) -> Result<Option<u64>, String> {
        let framebuffer = self.framebuffer;
        self.publish_texture(size, domain, |texture| {
            targets.copy_program(index, texture, framebuffer)
        })
    }

    fn publish_texture(
        &mut self,
        size: (usize, usize),
        domain: Domain,
        write: impl FnOnce(u32) -> Result<(), String>,
    ) -> Result<Option<u64>, String> {
        let Ok(mut pending) = PENDING.try_lock() else {
            return Ok(None);
        };
        pending.take_if(|frame| {
            Arc::ptr_eq(&frame.loan.group, &self.group)
                && frame.fence.ready(0).is_ok_and(|ready| ready)
        });
        drop(pending);
        let Some(slot) = self.acquire_slot()? else {
            return Ok(None);
        };
        let loan = Loan {
            group: Arc::clone(&self.group),
            slot,
        };
        let texture = self.texture(slot, size)?;
        write(texture)?;
        let fence = Arc::new(self.group.sync.fence(&self.group.context)?);
        self.copy_fences[slot] = Some(Arc::clone(&fence));
        unsafe { glFlush() };
        let token = NEXT_FRAME.fetch_add(1, Ordering::Relaxed);
        let Ok(mut pending) = PENDING.try_lock() else {
            return Ok(None);
        };
        pending.replace(SharedFrame {
            token,
            texture,
            domain,
            fence,
            loan,
        });
        Ok(Some(token))
    }

    fn acquire_slot(&self) -> Result<Option<usize>, String> {
        for (index, slot) in self.group.slots.iter().enumerate() {
            if let Some(fence) = &self.copy_fences[index]
                && !fence.ready(0)?
            {
                continue;
            }
            if slot.acquire() {
                return Ok(Some(index));
            }
        }
        Ok(None)
    }

    fn texture(&mut self, slot: usize, size: (usize, usize)) -> Result<u32, String> {
        let entry = self
            .textures
            .get_mut(slot)
            .ok_or("renderer.invalid: Invalid shared Program slot")?;
        if let Some((name, same_size)) = entry.take() {
            if size == same_size {
                *entry = Some((name, size));
                return Ok(name);
            }
            unsafe { glDeleteTextures(1, &name) };
        }
        let texture = Texture::allocate(size, (RGBA32UI, RGBA_INTEGER, UNSIGNED_INT), null())?;
        let name = texture.name;
        std::mem::forget(texture);
        *entry = Some((name, size));
        Ok(name)
    }
}

impl Drop for Producer {
    fn drop(&mut self) {
        if let Ok(mut pending) = PENDING.lock() {
            pending.take_if(|frame| Arc::ptr_eq(&frame.loan.group, &self.group));
        }
        for (slot, entry) in self.group.slots.iter().zip(&mut self.textures) {
            if let Some(name) = slot.retire(entry.take().map(|(name, _)| name)) {
                unsafe { glDeleteTextures(1, &name) };
            }
        }
        unsafe { glDeleteFramebuffers(1, &self.framebuffer) };
        self.copy_fences.iter_mut().for_each(|fence| {
            fence.take();
        });
    }
}

pub(crate) struct Upload {
    producer: Producer,
    _window: Window,
    import: Option<super::shared_import::Api>,
    copy_only: bool,
}

impl Upload {
    pub fn new() -> Result<Self, String> {
        let window = Window::offscreen((1, 1))?;
        Ok(Self {
            producer: Producer::new(&window)?,
            _window: window,
            import: None,
            copy_only: false,
        })
    }

    pub fn gpu_available(&self) -> bool {
        !self.copy_only
    }

    pub fn publish_vulkan(
        &mut self,
        renderer: &crate::render::vulkan::Renderer,
        size: (usize, usize),
        domain: Domain,
    ) -> Result<Option<u64>, String> {
        if self.copy_only {
            return Err(
                "renderer.fallback: Vulkan Program is using the float32 copy fallback".into(),
            );
        }
        let result = (|| {
            if self.import.is_none() {
                let (device, driver) = renderer.shared_identity()?;
                self.import = Some(super::shared_import::Api::load(device, driver)?);
            }
            let api = self
                .import
                .as_ref()
                .ok_or("renderer.unavailable: Shared Program import is unavailable")?;
            self.producer.publish_texture(size, domain, |texture| {
                renderer.share_program(|frame| api.copy(frame, texture, size))
            })
        })();
        if let Err(reason) = &result {
            if !reason.starts_with("renderer.busy:") {
                self.copy_only = true;
            }
        }
        result
    }

    pub fn publish(
        &mut self,
        size: (usize, usize),
        domain: Domain,
        words: &[u32],
    ) -> Result<Option<u64>, String> {
        if size.0.checked_mul(size.1).and_then(|n| n.checked_mul(4)) != Some(words.len()) {
            return Err("renderer.invalid: Invalid Vulkan Program composite size".into());
        }
        self.producer.publish_texture(size, domain, |texture| {
            unsafe {
                glActiveTexture(TEXTURE0);
                glBindTexture(TEXTURE_2D, texture);
                glTexSubImage2D(
                    TEXTURE_2D,
                    0,
                    0,
                    0,
                    size.0 as i32,
                    size.1 as i32,
                    RGBA_INTEGER,
                    UNSIGNED_INT,
                    words.as_ptr().cast(),
                );
            }
            check("upload Vulkan Program composite")
        })
    }
}

struct Loan {
    group: Arc<Group>,
    slot: usize,
}

impl Drop for Loan {
    fn drop(&mut self) {
        if let Some(name) = self.group.slots.get(self.slot).and_then(Slot::release) {
            self.group.context.delete_texture(name);
        }
    }
}

struct SharedFrame {
    token: u64,
    texture: u32,
    domain: Domain,
    fence: Arc<SyncFence>,
    loan: Loan,
}

pub(crate) struct External {
    sdr_program: Option<Program>,
    pattern: Option<Program>,
    capture: Capture,
    window: Window,
    group: Arc<Group>,
    surface_key: i64,
    hdr: Option<HdrTransfer>,
}

pub(crate) struct Destination {
    pub token: u64,
    pub surface_key: i64,
    pub hdr: Option<HdrTransfer>,
    pub viewport: Viewport,
    pub viewing: SdrViewing,
    pub presentation_time_us: i64,
}

pub(crate) fn present(
    external: &mut Option<External>,
    env: &JNIEnv,
    surface: &JObject,
    destination: Destination,
) -> Result<u64, String> {
    let frame = PENDING
        .lock()
        .map_err(|_| "renderer.unavailable: Shared Program frame is unavailable")?
        .take_if(|frame| frame.token == destination.token);
    let Some(frame) = frame else { return Ok(0) };
    if !frame.fence.ready(FENCE_WAIT_NS)? {
        return Ok(0);
    }
    if external
        .as_ref()
        .is_none_or(|sink| !sink.matches(&frame, &destination))
    {
        *external = None;
        *external = Some(External::open(env, surface, &frame, &destination)?);
    }
    let sink = external
        .as_mut()
        .ok_or("renderer.unavailable: Shared Program surface is unavailable")?;
    let drawn = sink.draw(&frame, &destination);
    unsafe {
        glFinish();
        glBindTexture(TEXTURE_2D, 0);
    };
    drop(frame);
    drawn?;
    sink.window.present_at(destination.presentation_time_us)?;
    if let Some(hdr) = sink.hdr {
        sink.window.confirm_hdr(hdr)?;
    }
    Ok(monotonic_us())
}

impl External {
    fn open(
        env: &JNIEnv,
        surface: &JObject,
        frame: &SharedFrame,
        destination: &Destination,
    ) -> Result<Self, String> {
        let window = Window::open_shared(env, surface, destination.hdr, &frame.loan.group.context)?;
        window.sync_to_display();
        Ok(Self {
            window,
            sdr_program: None,
            pattern: None,
            capture: Capture::default(),
            group: Arc::clone(&frame.loan.group),
            surface_key: destination.surface_key,
            hdr: destination.hdr,
        })
    }

    pub fn matches_surface(&self, key: i64, hdr: Option<HdrTransfer>) -> bool {
        self.surface_key == key && self.hdr == hdr
    }

    pub fn slate(&mut self, pattern: bool, area: Option<Viewport>) -> Result<u64, String> {
        external_window::slate(&self.window, &mut self.pattern, self.hdr, pattern, area)
    }

    fn matches(&self, frame: &SharedFrame, destination: &Destination) -> bool {
        self.matches_surface(destination.surface_key, destination.hdr)
            && Arc::ptr_eq(&self.group, &frame.loan.group)
    }

    fn draw(&mut self, frame: &SharedFrame, destination: &Destination) -> Result<(), String> {
        let (width, height) = self.window.size()?;
        let (x, y, w, h) = viewport(destination.viewport, width, height)?;
        unsafe {
            glClearBufferfv(COLOR, 0, [0.0, 0.0, 0.0, 1.0].as_ptr());
            glViewport(x, y, w, h);
            glActiveTexture(TEXTURE0);
            glBindTexture(TEXTURE_2D, frame.texture);
        }
        match self.hdr {
            Some(hdr) => self.capture.present(frame.domain, hdr),
            None => {
                if self.sdr_program.is_none() {
                    self.sdr_program = Some(Program::link(&sdr_shader())?);
                }
                let program = self
                    .sdr_program
                    .as_ref()
                    .ok_or("renderer.missing: Missing SDR presentation shader")?;
                program.use_program();
                program.integer(c"previous", 0);
                super::colour::present(program, frame.domain, Intent::Interactive);
                program.integer(
                    c"simulateSrgb",
                    i32::from(destination.viewing == SdrViewing::Srgb),
                );
                program.draw()
            }
        }
    }
}

fn sdr_shader() -> String {
    [
        super::monitor::HDR_HEADER,
        include_str!(concat!(env!("OUT_DIR"), "/colour.glsl")),
        include_str!("../shaders/colour.glsl"),
        include_str!("../shaders/present.glsl"),
        r"
uniform bool simulateSrgb;
void main() {
    vec4 pixel = presentPixel(readPixel(previous));
    if (simulateSrgb) {
        pixel.rgb = pow(max(decodeSrgb(clamp(pixel.rgb, 0.0, 1.0)), vec3(0.0)), vec3(1.0 / 2.4));
    }
    result = pixel;
}
",
    ]
    .concat()
}
