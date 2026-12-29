use super::device::{Device, check};
use super::ffi::*;
use super::memory::Buffer;
use super::pipelines::{Pipelines, Values};
use super::timer::Timer;
use super::upload::{Pixels, Upload};
use crate::render::gles::android::assets::Image;
use crate::render::gles::shaders::Shader;
use std::mem::zeroed;
use std::ptr::null;

pub struct Batch {
    device: Handle,
    pool: Handle,
    sets: Handle,
    cmd: Handle,
    capacity: u32,
    sampled_per_set: u32,
    completion: Handle,
    surface_pending: bool,
    pub decoder_device_lost: bool,
    used: u32,
    uniforms: Option<Buffer>,
    uploads: Vec<Upload>,
    retained: Vec<Buffer>,
    upload_index: usize,
}

impl Batch {
    pub fn new(device: &Device) -> Result<Self, String> {
        let d = device.raw;
        let mut batch = Self {
            device: d,
            pool: 0,
            sets: 0,
            cmd: 0,
            capacity: 0,
            sampled_per_set: 0,
            completion: 0,
            surface_pending: false,
            decoder_device_lost: false,
            used: 0,
            uniforms: None,
            uploads: Vec::new(),
            retained: Vec::new(),
            upload_index: 0,
        };
        unsafe {
            let pool = CommandPoolCreateInfo {
                s_type: 39,
                queue_family_index: device.adapter.family,
                ..zeroed()
            };
            check(
                vkCreateCommandPool(d, &pool, null(), &mut batch.pool),
                "command pool",
            )?;
            let info = CommandBufferAllocateInfo {
                s_type: 40,
                command_pool: batch.pool,
                command_buffer_count: 1,
                ..zeroed()
            };
            check(
                vkAllocateCommandBuffers(d, &info, &mut batch.cmd),
                "command buffer",
            )?;
        }
        Ok(batch)
    }

    fn reserve(&mut self, device: &Device, count: u32, sampled_per_set: u32) -> Result<(), String> {
        if count <= self.capacity && sampled_per_set <= self.sampled_per_set {
            return check(
                unsafe { vkResetDescriptorPool(self.device, self.sets, 0) },
                "reset sets",
            );
        }
        let sizes = [(7, 3), (6, 1), (1, sampled_per_set)].map(|(type_, n)| DescriptorPoolSize {
            type_,
            descriptor_count: count * n,
        });
        self.uniforms = Some(Buffer::new(device, 256 * count as u64, 16, true)?);
        unsafe {
            let pool = DescriptorPoolCreateInfo {
                s_type: 33,
                max_sets: count,
                pool_size_count: 3,
                p_pool_sizes: sizes.as_ptr(),
                ..zeroed()
            };
            let mut sets = 0;
            check(
                vkCreateDescriptorPool(self.device, &pool, null(), &mut sets),
                "descriptor pool",
            )?;
            vkDestroyDescriptorPool(self.device, self.sets, null());
            self.sets = sets;
        }
        self.capacity = count;
        self.sampled_per_set = sampled_per_set;
        Ok(())
    }

    pub fn command(&self) -> Handle {
        self.cmd
    }

    pub fn begin(
        &mut self,
        device: &Device,
        count: u32,
        first: &Buffer,
        timing: &Timer,
        sampled_per_set: u32,
    ) -> Result<(), String> {
        self.ensure_complete()?;
        self.reserve(device, count, sampled_per_set)?;
        self.used = 0;
        self.upload_index = 0;
        self.begin_commands()?;
        unsafe {
            timing.begin(self.cmd);
            self.barrier(0x1800, 0x1840, 0x1000, 0x1000);
            vkCmdFillBuffer(self.cmd, first.raw, 0, first.info().range_, 0);
        }
        self.barrier(0x1000, 0x1000, 0x800, 0x20);
        self.upload(device, &Pixels::source((1, 1), &[0])?)?;
        Ok(())
    }

    pub fn begin_commands(&mut self) -> Result<(), String> {
        if !self.poll_completion()? {
            return Err("renderer.busy: Vulkan commands are still in flight".into());
        }
        check(
            unsafe { vkResetCommandPool(self.device, self.pool, 0) },
            "reset commands",
        )?;
        let begin = CommandBufferBeginInfo {
            s_type: 42,
            flags: 1,
            ..unsafe { zeroed() }
        };
        check(unsafe { vkBeginCommandBuffer(self.cmd, &begin) }, "begin")
    }

    pub fn upload(&mut self, device: &Device, pixels: &Pixels) -> Result<Handle, String> {
        let index = self.upload_index;
        if index == self.uploads.len() {
            self.uploads.push(Upload::new(device, pixels)?);
        } else if !self.uploads[index].fits(pixels) {
            self.uploads[index] = Upload::new(device, pixels)?;
        }
        let upload = &mut self.uploads[index];
        upload.copy(self.cmd, pixels);
        self.upload_index += 1;
        Ok(upload.image.view)
    }

    pub fn read_back(
        &mut self,
        device: &Device,
        pixels: &Pixels,
        out: &Buffer,
    ) -> Result<(), String> {
        let index = self.upload_index;
        self.upload(device, pixels)?;
        let upload = self
            .uploads
            .get(index)
            .ok_or("renderer.missing: Missing Vulkan upload")?;
        upload.copy_out(self.cmd, out);
        Ok(())
    }

    pub fn copy_program(&self, source: &Buffer, output: &Buffer) {
        self.barrier(0x1800, 0x1040, 0x1000, 0x800);
        let region = BufferCopy {
            src_offset: 0,
            dst_offset: 0,
            size: output.info().range_,
        };
        unsafe { vkCmdCopyBuffer(self.cmd, source.raw, output.raw, 1, &region) };
        self.barrier(0x1000, 0x1000, 0x4000, 0x2000);
    }

    fn descriptors(
        &mut self,
        programs: &Pipelines,
        values: Values,
    ) -> Result<(Handle, DescriptorBufferInfo), String> {
        if self.used >= self.capacity {
            return Err("renderer.limit: Vulkan pass count exceeded".into());
        }
        let mut set = 0;
        let info = DescriptorSetAllocateInfo {
            s_type: 34,
            descriptor_pool: self.sets,
            descriptor_set_count: 1,
            p_set_layouts: &programs.descriptors,
            p_next: null(),
        };
        check(
            unsafe { vkAllocateDescriptorSets(self.device, &info, &mut set) },
            "allocate set",
        )?;
        let offset = self.used as usize * 64;
        self.used += 1;
        let uniform = self
            .uniforms
            .as_mut()
            .ok_or("renderer.missing: Missing uniform buffer")?;
        uniform.words()[offset..offset + 64].copy_from_slice(&values.words());
        let binding = DescriptorBufferInfo {
            buffer: uniform.raw,
            range_: 256,
            offset: offset as u64 * 4,
        };
        Ok((set, binding))
    }

    pub fn dispatch(
        &mut self,
        programs: &Pipelines,
        shader: Shader,
        size: (usize, usize),
        buffers: [&Buffer; 3],
        values: Values,
        asset: Option<Handle>,
    ) -> Result<(), String> {
        let (set, uniform) = self.descriptors(programs, values)?;
        let view = asset.unwrap_or_else(|| self.uploads[0].image.view);
        let [current, reference, target] = buffers.map(Buffer::info);
        programs.update(set, &[current, reference, target, uniform], view);
        unsafe {
            vkCmdBindPipeline(self.cmd, 1, programs.stages[shader as usize]);
            vkCmdBindDescriptorSets(self.cmd, 1, programs.layout, 0, 1, &set, 0, null());
            vkCmdDispatch(
                self.cmd,
                size.0.div_ceil(8) as u32,
                size.1.div_ceil(8) as u32,
                1,
            );
        }
        self.barrier(0x800, 0x40, 0x800, 0x60);
        Ok(())
    }

    fn barrier(&self, source: u32, source_access: u32, target: u32, target_access: u32) {
        unsafe {
            let barrier = MemoryBarrier {
                s_type: 46,
                src_access_mask: source_access,
                dst_access_mask: target_access,
                ..zeroed()
            };
            vkCmdPipelineBarrier(
                self.cmd,
                source,
                target,
                0,
                1,
                &barrier,
                0,
                null(),
                0,
                null(),
            );
        }
    }

    fn queue(
        &mut self,
        device: &Device,
        fence: Handle,
        wait: Option<(Handle, u32)>,
    ) -> Result<(), String> {
        self.uploads.truncate(self.upload_index);
        self.barrier(0x800, 0x40, 0x4000, 0x2000);
        check(unsafe { vkEndCommandBuffer(self.cmd) }, "finish recording")?;
        let mut submit = SubmitInfo {
            s_type: 4,
            command_buffer_count: 1,
            p_command_buffers: &self.cmd,
            ..unsafe { zeroed() }
        };
        if let Some((semaphore, stage)) = wait {
            submit.wait_semaphore_count = 1;
            submit.p_wait_semaphores = &semaphore;
            submit.p_wait_dst_stage_mask = &stage;
        }
        let _queue = device.queue_lock()?;
        let status = unsafe { vkQueueSubmit(device.queue, 1, &submit, fence) };
        if fence != 0 && status == -4 {
            self.decoder_device_lost = true;
        }
        check(status, "submit")
    }

    pub fn submit(&mut self, device: &Device) -> Result<(), String> {
        self.submit_with_fence(device, false, None)
    }

    pub fn submit_surface(&mut self, device: &Device) -> Result<(), String> {
        self.submit_with_fence(device, true, None)?;
        self.finish_surface(150_000_000)
    }

    pub fn submit_waiting(
        &mut self,
        device: &Device,
        semaphore: Handle,
        stage: u32,
        timeout_ns: u64,
    ) -> Result<(), String> {
        self.submit_with_fence(device, false, Some((semaphore, stage)))?;
        self.complete(timeout_ns)
    }

    pub fn submit_and_wait(&mut self, device: &Device, timeout_ns: u64) -> Result<(), String> {
        self.submit(device)?;
        self.complete(timeout_ns)
    }

    pub fn complete(&mut self, timeout_ns: u64) -> Result<(), String> {
        self.wait_for_completion(timeout_ns)
    }

    pub fn retain_until_complete(&mut self, buffer: Buffer) {
        self.retained.push(buffer);
    }

    pub fn completion_pending(&self) -> bool {
        self.completion != 0
    }

    fn submit_with_fence(
        &mut self,
        device: &Device,
        surface: bool,
        wait: Option<(Handle, u32)>,
    ) -> Result<(), String> {
        self.ensure_complete()?;
        let info = FenceCreateInfo {
            s_type: 8,
            p_next: null(),
            flags: 0,
        };
        let mut fence = 0;
        check(
            unsafe { vkCreateFence(self.device, &info, null(), &mut fence) },
            "create frame fence",
        )?;
        if let Err(error) = self.queue(device, fence, wait) {
            unsafe { vkDestroyFence(self.device, fence, null()) };
            return Err(error);
        }
        self.completion = fence;
        self.surface_pending = surface;
        Ok(())
    }

    pub fn pending(&self) -> bool {
        self.surface_pending && self.completion != 0
    }

    pub fn finish_surface(&mut self, timeout_ns: u64) -> Result<(), String> {
        self.wait_for_completion(timeout_ns)
    }

    pub fn ensure_complete(&mut self) -> Result<(), String> {
        if self.poll_completion()? {
            Ok(())
        } else {
            Err("renderer.busy: Vulkan commands are still in flight".into())
        }
    }

    pub fn poll_completion(&mut self) -> Result<bool, String> {
        match self.wait_for_completion(0) {
            Ok(()) => Ok(true),
            Err(error) if error == "renderer.busy: Vulkan commands are still in flight" => {
                Ok(false)
            }
            Err(error) => Err(error),
        }
    }

    fn wait_for_completion(&mut self, timeout_ns: u64) -> Result<(), String> {
        if self.completion == 0 {
            self.surface_pending = false;
            self.retained.clear();
            return Ok(());
        }
        let result = unsafe { vkWaitForFences(self.device, 1, &self.completion, 1, timeout_ns) };
        if result == 2 {
            return Err("renderer.busy: Vulkan commands are still in flight".into());
        }
        if result == -4 {
            self.decoder_device_lost = true;
        }
        if result == 0 || result == -4 {
            unsafe { vkDestroyFence(self.device, self.completion, null()) };
            self.completion = 0;
            self.surface_pending = false;
            self.retained.clear();
        }
        check(result, "wait for Vulkan commands")
    }
}

impl Drop for Batch {
    fn drop(&mut self) {
        unsafe {
            if self.completion != 0 {
                vkDestroyFence(self.device, self.completion, null());
            }
            vkDestroyCommandPool(self.device, self.pool, null());
            vkDestroyDescriptorPool(self.device, self.sets, null());
        }
    }
}
