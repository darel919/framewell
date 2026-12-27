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
    pending: Handle,
    pub decoder_device_lost: bool,
    used: u32,
    uniforms: Option<Buffer>,
    uploads: Vec<Upload>,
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
            pending: 0,
            decoder_device_lost: false,
            used: 0,
            uniforms: None,
            uploads: Vec::new(),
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
        if self.pending != 0 {
            return Err("renderer.busy: A decoder frame is still in use by Vulkan".into());
        }
        self.reserve(device, count, sampled_per_set)?;
        self.used = 0;
        self.upload_index = 0;
        self.begin_commands()?;
        unsafe {
            timing.begin(self.cmd);
            vkCmdFillBuffer(self.cmd, first.raw, 0, first.info().range_, 0);
        }
        self.barrier(0x1000, 0x1000, 0x800, 0x20);
        self.upload(device, &Pixels::source((1, 1), &[0])?)?;
        Ok(())
    }

    pub fn begin_commands(&self) -> Result<(), String> {
        if self.pending() {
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

    fn barrier(&self, source: u32, writes: u32, target: u32, reads: u32) {
        unsafe {
            let barrier = MemoryBarrier {
                s_type: 46,
                src_access_mask: writes,
                dst_access_mask: reads,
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

    fn queue(&mut self, queue: Handle, fence: Handle) -> Result<(), String> {
        self.uploads.truncate(self.upload_index);
        self.barrier(0x800, 0x40, 0x4000, 0x2000);
        check(unsafe { vkEndCommandBuffer(self.cmd) }, "finish recording")?;
        let submit = SubmitInfo {
            s_type: 4,
            command_buffer_count: 1,
            p_command_buffers: &self.cmd,
            ..unsafe { zeroed() }
        };
        let status = unsafe { vkQueueSubmit(queue, 1, &submit, fence) };
        if fence != 0 && status == -4 {
            self.decoder_device_lost = true;
        }
        check(status, "submit")
    }

    pub fn submit(&mut self, queue: Handle) -> Result<(), String> {
        self.queue(queue, 0)?;
        check(unsafe { vkQueueWaitIdle(queue) }, "wait for frame")
    }

    pub fn submit_surface(&mut self, queue: Handle) -> Result<(), String> {
        let info = FenceCreateInfo {
            s_type: 8,
            p_next: null(),
            flags: 0,
        };
        let mut fence = 0;
        check(
            unsafe { vkCreateFence(self.device, &info, null(), &mut fence) },
            "create decoder fence",
        )?;
        if let Err(error) = self.queue(queue, fence) {
            unsafe { vkDestroyFence(self.device, fence, null()) };
            return Err(error);
        }
        self.pending = fence;
        self.finish_surface(150_000_000)
    }

    pub fn pending(&self) -> bool {
        self.pending != 0
    }

    pub fn finish_surface(&mut self, timeout_ns: u64) -> Result<(), String> {
        if self.pending == 0 {
            return Ok(());
        }
        let result = unsafe { vkWaitForFences(self.device, 1, &self.pending, 1, timeout_ns) };
        if result == -4 {
            self.decoder_device_lost = true;
        }
        if matches!(result, 0 | -4) {
            unsafe { vkDestroyFence(self.device, self.pending, null()) };
            self.pending = 0;
        }
        check(result, "wait for the decoder-buffer submission")
    }
}

impl Drop for Batch {
    fn drop(&mut self) {
        unsafe {
            vkDestroyCommandPool(self.device, self.pool, null());
            vkDestroyDescriptorPool(self.device, self.sets, null());
        }
    }
}
