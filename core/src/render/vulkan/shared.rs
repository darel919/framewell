mod api;

use self::api::*;
use super::Renderer;
use super::device::{Device, Lifetime, check};
use super::ffi::*;
use super::memory::Buffer;
use std::mem::zeroed;
use std::os::fd::{FromRawFd, OwnedFd};
use std::ptr::{from_ref, null};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};

const MAX_IN_FLIGHT: usize = 2;

pub(crate) struct Export {
    _lifetime: Arc<Lifetime>,
    device: Handle,
    queue: Handle,
    family: u32,
    buffer: Handle,
    memory: Handle,
    ready: Handle,
    command_pool: Handle,
    command: Handle,
    fence: Handle,
    source: Handle,
    pub bytes: u64,
    pub allocation: u64,
}

pub(crate) struct Submissions {
    state: Mutex<SubmissionState>,
}

struct SubmissionState {
    in_flight: Vec<Export>,
    retired_sources: Vec<Buffer>,
}

impl Submissions {
    pub(crate) fn new() -> Self {
        Self {
            state: Mutex::new(SubmissionState {
                in_flight: Vec::with_capacity(MAX_IN_FLIGHT),
                retired_sources: Vec::new(),
            }),
        }
    }

    pub(crate) fn reap(&self) -> Result<(), String> {
        self.try_state()?.reap()
    }

    pub(crate) fn ready(&self) -> Result<bool, String> {
        let mut state = match self.state.try_lock() {
            Ok(state) => state,
            Err(TryLockError::WouldBlock) => return Ok(false),
            Err(TryLockError::Poisoned(_)) => {
                return Err(
                    "renderer.unavailable: Vulkan Program submissions are unavailable".into(),
                );
            }
        };
        state.reap()?;
        Ok(state.in_flight.is_empty())
    }

    pub(crate) fn retire_targets(&self, targets: &mut Vec<Buffer>) -> Result<(), String> {
        let mut state = self.try_state()?;
        state.reap()?;
        let sources = state
            .in_flight
            .iter()
            .map(|submission| submission.source)
            .collect::<Vec<_>>();
        for target in targets.drain(..) {
            if sources.contains(&target.raw) {
                state.retired_sources.push(target);
            }
        }
        state.release_retired_sources();
        Ok(())
    }

    fn try_state(&self) -> Result<MutexGuard<'_, SubmissionState>, String> {
        match self.state.try_lock() {
            Ok(state) => Ok(state),
            Err(TryLockError::WouldBlock) => {
                Err("renderer.busy: Vulkan Program submissions are in progress".into())
            }
            Err(TryLockError::Poisoned(_)) => {
                Err("renderer.unavailable: Vulkan Program submissions are unavailable".into())
            }
        }
    }
}

impl SubmissionState {
    fn reap(&mut self) -> Result<(), String> {
        let mut index = 0;
        while index < self.in_flight.len() {
            if self.in_flight[index].completed()? {
                drop(self.in_flight.swap_remove(index));
            } else {
                index += 1;
            }
        }
        self.release_retired_sources();
        Ok(())
    }

    fn release_retired_sources(&mut self) {
        let active_sources = self
            .in_flight
            .iter()
            .map(|submission| submission.source)
            .collect::<Vec<_>>();
        self.retired_sources
            .retain(|buffer| active_sources.contains(&buffer.raw));
    }
}

impl Renderer {
    pub(crate) fn shared_identity(&self) -> Result<([u8; 16], [u8; 16]), String> {
        if !self.device.shared_memory {
            return Err(
                "renderer.unavailable: Vulkan external memory and semaphore FDs are unavailable"
                    .into(),
            );
        }
        let identity = identity(self.device.adapter.physical);
        Ok((identity.device, identity.driver))
    }

    pub(crate) fn share_program<T>(
        &self,
        receive: impl FnOnce(&Export) -> Result<T, String>,
    ) -> Result<T, String> {
        let source = self
            .program_index
            .and_then(|index| self.targets.get(index))
            .ok_or("renderer.unavailable: No completed Vulkan Program frame")?;
        let mut state = self.shared_submissions.try_state()?;
        state.reap()?;
        if state.in_flight.len() >= MAX_IN_FLIGHT {
            return Err("renderer.busy: Vulkan external Program queue is full".into());
        }
        let mut frame = Export::new(&self.device, source.info().range_)?;
        frame.source = source.raw;
        frame.copy(source)?;
        state.in_flight.push(frame);
        let frame = state
            .in_flight
            .last()
            .ok_or("renderer.missing: Missing Vulkan Program submission")?;
        receive(frame)
    }
}

impl Export {
    fn new(device: &Device, bytes: u64) -> Result<Self, String> {
        if !device.shared_memory {
            return Err("renderer.unavailable: Vulkan shared Program memory is unavailable".into());
        }
        check_buffer(device.adapter.physical)?;
        let mut frame = Self {
            _lifetime: device.lifetime(),
            device: device.raw,
            queue: device.queue,
            family: device.adapter.family,
            buffer: 0,
            memory: 0,
            ready: 0,
            command_pool: 0,
            command: 0,
            fence: 0,
            source: 0,
            bytes,
            allocation: 0,
        };
        frame.create_buffer()?;
        frame.allocate_memory(device)?;
        frame.create_semaphore()?;
        frame.create_submission()?;
        Ok(frame)
    }

    fn create_buffer(&mut self) -> Result<(), String> {
        let external = ExportInfo {
            s_type: 1_000_072_000,
            next: null(),
            handles: OPAQUE_FD,
        };
        let info = BufferCreateInfo {
            s_type: 12,
            p_next: from_ref(&external).cast(),
            size: self.bytes,
            usage: 2,
            ..unsafe { zeroed() }
        };
        check(
            unsafe { vkCreateBuffer(self.device, &info, null(), &mut self.buffer) },
            "create shared Program buffer",
        )?;
        Ok(())
    }

    fn allocate_memory(&mut self, device: &Device) -> Result<(), String> {
        let mut requirements = unsafe { zeroed() };
        unsafe { vkGetBufferMemoryRequirements(self.device, self.buffer, &mut requirements) };
        self.allocation = requirements.size;
        let dedicated = MemoryDedicatedAllocateInfo {
            s_type: 1_000_127_001,
            p_next: null(),
            image: 0,
            buffer: self.buffer,
        };
        let export = ExportInfo {
            s_type: 1_000_072_002,
            next: from_ref(&dedicated).cast(),
            handles: OPAQUE_FD,
        };
        self.memory = device.allocate_chained(requirements, 1, from_ref(&export).cast())?;
        check(
            unsafe { vkBindBufferMemory(self.device, self.buffer, self.memory, 0) },
            "bind shared Program buffer",
        )?;
        Ok(())
    }

    fn create_semaphore(&mut self) -> Result<(), String> {
        let export = ExportInfo {
            s_type: 1_000_077_000,
            next: null(),
            handles: OPAQUE_FD,
        };
        let info = SemaphoreInfo {
            s_type: 9,
            next: from_ref(&export).cast(),
            flags: 0,
        };
        check(
            unsafe { vkCreateSemaphore(self.device, &info, null(), &mut self.ready) },
            "create shared Program semaphore",
        )?;
        Ok(())
    }

    fn create_submission(&mut self) -> Result<(), String> {
        let pool = CommandPoolCreateInfo {
            s_type: 39,
            queue_family_index: self.family,
            ..unsafe { zeroed() }
        };
        check(
            unsafe { vkCreateCommandPool(self.device, &pool, null(), &mut self.command_pool) },
            "create shared Program command pool",
        )?;
        let allocation = CommandBufferAllocateInfo {
            s_type: 40,
            command_pool: self.command_pool,
            command_buffer_count: 1,
            ..unsafe { zeroed() }
        };
        check(
            unsafe { vkAllocateCommandBuffers(self.device, &allocation, &mut self.command) },
            "allocate shared Program command buffer",
        )?;
        let info = FenceCreateInfo {
            s_type: 8,
            p_next: null(),
            flags: 0,
        };
        check(
            unsafe { vkCreateFence(self.device, &info, null(), &mut self.fence) },
            "create shared Program fence",
        )
    }

    fn copy(&mut self, source: &Buffer) -> Result<(), String> {
        let begin = CommandBufferBeginInfo {
            s_type: 42,
            flags: 1,
            ..unsafe { zeroed() }
        };
        check(
            unsafe { vkBeginCommandBuffer(self.command, &begin) },
            "begin shared Program copy",
        )?;
        let visibility = MemoryBarrier {
            s_type: 46,
            p_next: null(),
            src_access_mask: 0x40,
            dst_access_mask: 0x800,
        };
        let copy = BufferCopy {
            src_offset: 0,
            dst_offset: 0,
            size: self.bytes,
        };
        let ownership = BufferBarrier {
            s_type: 44,
            next: null(),
            source_access: 0x1000,
            target_access: 0,
            source_family: self.family,
            target_family: u32::MAX - 1,
            buffer: self.buffer,
            offset: 0,
            size: self.bytes,
        };
        unsafe {
            vkCmdPipelineBarrier(
                self.command,
                0x800,
                0x1000,
                0,
                1,
                &visibility,
                0,
                null(),
                0,
                null(),
            );
            vkCmdCopyBuffer(self.command, source.raw, self.buffer, 1, &copy);
            vkCmdPipelineBarrier(
                self.command,
                0x1000,
                0x2000,
                0,
                0,
                null(),
                1,
                from_ref(&ownership).cast(),
                0,
                null(),
            );
        }
        check(
            unsafe { vkEndCommandBuffer(self.command) },
            "record shared Program copy",
        )?;
        let submit = SubmitInfo {
            s_type: 4,
            command_buffer_count: 1,
            p_command_buffers: &self.command,
            signal_semaphore_count: 1,
            p_signal_semaphores: &self.ready,
            ..unsafe { zeroed() }
        };
        let _queue = self._lifetime.try_queue_lock()?;
        check(
            unsafe { vkQueueSubmit(self.queue, 1, &submit, self.fence) },
            "submit shared Program copy",
        )?;
        Ok(())
    }

    fn completed(&self) -> Result<bool, String> {
        match unsafe { vkWaitForFences(self.device, 1, &self.fence, 1, 0) } {
            0 => Ok(true),
            2 => Ok(false),
            -4 => Ok(true),
            result => check(result, "check shared Program fence").map(|_| false),
        }
    }

    pub fn memory_fd(&self) -> Result<OwnedFd, String> {
        self.fd(c"vkGetMemoryFdKHR", 1_000_074_002, self.memory)
    }

    pub fn semaphore_fd(&self) -> Result<OwnedFd, String> {
        self.fd(c"vkGetSemaphoreFdKHR", 1_000_079_001, self.ready)
    }

    fn fd(&self, name: &std::ffi::CStr, s_type: u32, object: Handle) -> Result<OwnedFd, String> {
        let address = unsafe { vkGetDeviceProcAddr(self.device, name.as_ptr().cast()) };
        if address.is_null() {
            return Err("renderer.unavailable: Vulkan Program FD export is unavailable".into());
        }
        let export = unsafe { std::mem::transmute::<*const std::ffi::c_void, GetFd>(address) };
        let info = FdInfo {
            s_type,
            next: null(),
            object,
            kind: OPAQUE_FD,
        };
        let mut fd = -1;
        check(
            unsafe { export(self.device, &info, &mut fd) },
            "export Program FD",
        )?;
        if fd < 0 {
            return Err("renderer.failed: Vulkan exported an invalid Program FD".into());
        }
        Ok(unsafe { OwnedFd::from_raw_fd(fd) })
    }
}

impl Drop for Export {
    fn drop(&mut self) {
        unsafe {
            if self.fence != 0 {
                vkDestroyFence(self.device, self.fence, null());
            }
            if self.command_pool != 0 {
                vkDestroyCommandPool(self.device, self.command_pool, null());
            }
            if self.ready != 0 {
                vkDestroySemaphore(self.device, self.ready, null());
            }
            if self.buffer != 0 {
                vkDestroyBuffer(self.device, self.buffer, null());
            }
            if self.memory != 0 {
                vkFreeMemory(self.device, self.memory, null());
            }
        }
    }
}
