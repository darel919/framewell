use super::egl::{ShareContext, error, proc_address};
use std::ffi::c_void;

type Handle = *mut c_void;
const NONE: i32 = 0x3038;

type CreateSync = unsafe extern "C" fn(Handle, u32, *const i32) -> Handle;
type WaitSync = unsafe extern "C" fn(Handle, Handle, i32, u64) -> i32;
type DestroySync = unsafe extern "C" fn(Handle, Handle) -> u32;

pub(super) struct SyncApi {
    create: CreateSync,
    wait: WaitSync,
    destroy: DestroySync,
}

impl SyncApi {
    pub fn load() -> Result<Self, String> {
        let create = proc_address(c"eglCreateSyncKHR");
        let wait = proc_address(c"eglClientWaitSyncKHR");
        let destroy = proc_address(c"eglDestroySyncKHR");
        if create.is_null() || wait.is_null() || destroy.is_null() {
            return Err("renderer.unavailable: EGL frame fences are unavailable".into());
        }
        Ok(unsafe {
            Self {
                create: std::mem::transmute::<*const c_void, CreateSync>(create),
                wait: std::mem::transmute::<*const c_void, WaitSync>(wait),
                destroy: std::mem::transmute::<*const c_void, DestroySync>(destroy),
            }
        })
    }

    pub fn fence(&self, share: &ShareContext) -> Result<SyncFence, String> {
        const FENCE: u32 = 0x30F9;
        let display = share.display as Handle;
        let sync = unsafe { (self.create)(display, FENCE, [NONE].as_ptr()) };
        if sync.is_null() {
            return Err(error("create shared Program fence"));
        }
        Ok(SyncFence {
            display: share.display,
            sync: sync as usize,
            wait: self.wait,
            destroy: self.destroy,
        })
    }
}

pub(super) struct SyncFence {
    display: usize,
    sync: usize,
    wait: WaitSync,
    destroy: DestroySync,
}

impl SyncFence {
    pub fn ready(&self, timeout_ns: u64) -> Result<bool, String> {
        const CONDITION_SATISFIED: i32 = 0x30F6;
        const TIMEOUT_EXPIRED: i32 = 0x30F5;
        match unsafe { (self.wait)(self.display as Handle, self.sync as Handle, 0, timeout_ns) } {
            CONDITION_SATISFIED => Ok(true),
            TIMEOUT_EXPIRED => Ok(false),
            _ => Err(error("wait for shared Program fence")),
        }
    }
}

impl Drop for SyncFence {
    fn drop(&mut self) {
        unsafe { (self.destroy)(self.display as Handle, self.sync as Handle) };
    }
}
