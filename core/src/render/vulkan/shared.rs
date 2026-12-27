mod api;

use self::api::*;
use super::device::{Device, check};
use super::ffi::*;
use super::memory::Buffer;
use super::{Batch, Renderer};
use std::mem::zeroed;
use std::os::fd::{FromRawFd, OwnedFd};
use std::ptr::{from_ref, null};

pub(crate) struct Export<'a> {
    device: &'a Device,
    buffer: Handle,
    memory: Handle,
    ready: Handle,
    pub bytes: u64,
    pub allocation: u64,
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
        receive: impl FnOnce(&Export<'_>) -> Result<T, String>,
    ) -> Result<T, String> {
        let source = self
            .program_index
            .and_then(|index| self.targets.get(index))
            .ok_or("renderer.unavailable: No completed Vulkan Program frame")?;
        let frame = Export::new(&self.device, source.info().range_)?;
        frame.copy(&self.batch, source)?;
        receive(&frame)
    }
}

impl<'a> Export<'a> {
    fn new(device: &'a Device, bytes: u64) -> Result<Self, String> {
        if !device.shared_memory {
            return Err("renderer.unavailable: Vulkan shared Program memory is unavailable".into());
        }
        check_buffer(device.adapter.physical)?;
        let mut frame = Self {
            device,
            buffer: 0,
            memory: 0,
            ready: 0,
            bytes,
            allocation: 0,
        };
        frame.create_buffer()?;
        frame.allocate_memory()?;
        frame.create_semaphore()?;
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
            unsafe { vkCreateBuffer(self.device.raw, &info, null(), &mut self.buffer) },
            "create shared Program buffer",
        )?;
        Ok(())
    }

    fn allocate_memory(&mut self) -> Result<(), String> {
        let mut requirements = unsafe { zeroed() };
        unsafe { vkGetBufferMemoryRequirements(self.device.raw, self.buffer, &mut requirements) };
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
        self.memory = self
            .device
            .allocate_chained(requirements, 1, from_ref(&export).cast())?;
        check(
            unsafe { vkBindBufferMemory(self.device.raw, self.buffer, self.memory, 0) },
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
            unsafe { vkCreateSemaphore(self.device.raw, &info, null(), &mut self.ready) },
            "create shared Program semaphore",
        )?;
        Ok(())
    }

    fn copy(&self, batch: &Batch, source: &Buffer) -> Result<(), String> {
        batch.begin_commands()?;
        let command = batch.command();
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
            source_family: self.device.adapter.family,
            target_family: u32::MAX - 1,
            buffer: self.buffer,
            offset: 0,
            size: self.bytes,
        };
        unsafe {
            vkCmdPipelineBarrier(
                command,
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
            vkCmdCopyBuffer(command, source.raw, self.buffer, 1, &copy);
            vkCmdPipelineBarrier(
                command,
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
            unsafe { vkEndCommandBuffer(command) },
            "record shared Program copy",
        )?;
        self.submit_copy(command)
    }

    fn submit_copy(&self, command: Handle) -> Result<(), String> {
        let submit = SubmitInfo {
            s_type: 4,
            command_buffer_count: 1,
            p_command_buffers: &command,
            signal_semaphore_count: 1,
            p_signal_semaphores: &self.ready,
            ..unsafe { zeroed() }
        };
        check(
            unsafe { vkQueueSubmit(self.device.queue, 1, &submit, 0) },
            "submit shared Program copy",
        )?;
        check(
            unsafe { vkQueueWaitIdle(self.device.queue) },
            "finish shared Program copy",
        )
    }

    pub fn memory_fd(&self) -> Result<OwnedFd, String> {
        self.fd(c"vkGetMemoryFdKHR", 1_000_074_002, self.memory)
    }

    pub fn semaphore_fd(&self) -> Result<OwnedFd, String> {
        self.fd(c"vkGetSemaphoreFdKHR", 1_000_079_001, self.ready)
    }

    fn fd(&self, name: &std::ffi::CStr, s_type: u32, object: Handle) -> Result<OwnedFd, String> {
        let address = unsafe { vkGetDeviceProcAddr(self.device.raw, name.as_ptr().cast()) };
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
            unsafe { export(self.device.raw, &info, &mut fd) },
            "export Program FD",
        )?;
        if fd < 0 {
            return Err("renderer.failed: Vulkan exported an invalid Program FD".into());
        }
        Ok(unsafe { OwnedFd::from_raw_fd(fd) })
    }
}

impl Drop for Export<'_> {
    fn drop(&mut self) {
        unsafe {
            vkDestroySemaphore(self.device.raw, self.ready, null());
            vkDestroyBuffer(self.device.raw, self.buffer, null());
            vkFreeMemory(self.device.raw, self.memory, null());
        }
    }
}
