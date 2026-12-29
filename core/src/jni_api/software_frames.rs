use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError, Weak};

use super::boundary::{guarded, new_ints};
use jni::JNIEnv;
use jni::objects::JObject;
use jni::sys::{jintArray, jlong};

const BUFFER_COUNT: usize = 5;

struct FrameStore {
    next_handle: i64,
    frames: HashMap<i64, Arc<SoftwareFrame>>,
    buffers: Vec<Vec<i32>>,
    active_buffers: usize,
}

struct SoftwareFramePool {
    state: Mutex<FrameStore>,
    available: Condvar,
}

fn store() -> &'static Arc<SoftwareFramePool> {
    static STORE: OnceLock<Arc<SoftwareFramePool>> = OnceLock::new();
    STORE.get_or_init(|| {
        Arc::new(SoftwareFramePool {
            state: Mutex::new(FrameStore {
                next_handle: 0,
                frames: HashMap::new(),
                buffers: Vec::new(),
                active_buffers: 0,
            }),
            available: Condvar::new(),
        })
    })
}

pub(crate) struct SoftwareFrameBuffer {
    values: Vec<i32>,
    store: Weak<SoftwareFramePool>,
}

impl SoftwareFrameBuffer {
    pub(crate) fn values(&self) -> &[i32] {
        &self.values
    }

    pub(crate) fn values_mut(&mut self) -> &mut [i32] {
        &mut self.values
    }
}

impl Drop for SoftwareFrameBuffer {
    fn drop(&mut self) {
        let Some(store) = self.store.upgrade() else {
            return;
        };
        let mut state = store.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.active_buffers > 0 {
            state.active_buffers -= 1;
        }
        state.buffers.push(std::mem::take(&mut self.values));
        drop(state);
        store.available.notify_one();
    }
}

pub(crate) struct SoftwareFrame {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) pixel_count: usize,
    pub(crate) hdr_request: i32,
    pub(crate) hdr_offset: Option<usize>,
    buffer: SoftwareFrameBuffer,
}

impl SoftwareFrame {
    pub(crate) fn new(
        width: usize,
        height: usize,
        pixel_count: usize,
        hdr_request: i32,
        hdr_offset: Option<usize>,
        buffer: SoftwareFrameBuffer,
    ) -> Self {
        Self {
            width,
            height,
            pixel_count,
            hdr_request,
            hdr_offset,
            buffer,
        }
    }

    pub(crate) fn pixels(&self) -> &[i32] {
        self.buffer.values()
    }
}

pub(crate) fn buffer(length: usize) -> Result<SoftwareFrameBuffer, String> {
    let store_ref = store().clone();
    let mut values = {
        let mut state = store_ref
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        loop {
            if let Some(values) = state.buffers.pop() {
                state.active_buffers += 1;
                break values;
            }
            if state.active_buffers < BUFFER_COUNT {
                state.active_buffers += 1;
                break Vec::new();
            }
            state = store_ref
                .available
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    };
    let mut buffer = SoftwareFrameBuffer {
        values: std::mem::take(&mut values),
        store: Arc::downgrade(&store_ref),
    };
    if buffer.values.capacity() < length {
        let additional = length - buffer.values.len();
        buffer
            .values
            .try_reserve_exact(additional)
            .map_err(|error| error.to_string())?;
    }
    buffer.values.resize(length, 0);
    buffer.values.fill(0);
    Ok(buffer)
}

pub(crate) fn insert(frame: SoftwareFrame) -> Result<i64, String> {
    let mut store = store().state.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(handle) = store.next_handle.checked_add(1) else {
        drop(store);
        drop(frame);
        return Err("softwareFrame.handleOverflow".into());
    };
    store.next_handle = handle;
    store.frames.insert(handle, Arc::new(frame));
    Ok(handle)
}

pub(crate) fn get(handle: i64) -> Result<Arc<SoftwareFrame>, String> {
    store()
        .state
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .frames
        .get(&handle)
        .cloned()
        .ok_or_else(|| "softwareFrame.closed".to_owned())
}

pub(crate) fn retain(handle: i64) -> Result<i64, String> {
    let mut store = store().state.lock().unwrap_or_else(PoisonError::into_inner);
    let frame = store
        .frames
        .get(&handle)
        .cloned()
        .ok_or_else(|| "softwareFrame.closed".to_owned())?;
    let retained = store
        .next_handle
        .checked_add(1)
        .ok_or_else(|| "softwareFrame.handleOverflow".to_owned())?;
    store.next_handle = retained;
    store.frames.insert(retained, frame);
    Ok(retained)
}

pub(crate) fn release(handle: i64) {
    let frame = store()
        .state
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .frames
        .remove(&handle);
    drop(frame);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_retainSoftwareFrame(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jlong {
    guarded(&mut env, 0, |_| retain(handle))
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_releaseSoftwareFrame(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
) {
    guarded(&mut env, (), |_| {
        release(handle);
        Ok(())
    });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_framewell_engine_NativeCore_copySoftwareFrame(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jintArray {
    guarded(&mut env, std::ptr::null_mut(), |env| {
        let frame = get(handle)?;
        let pixels = frame
            .pixels()
            .get(..frame.pixel_count)
            .ok_or("softwareFrame.invalidBuffer")?;
        new_ints(env, pixels)
    })
}
