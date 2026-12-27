use super::super::device::{Device, check};
use super::super::ffi::*;
use super::super::{Batch, Buffer};
use super::ffi::Extent;
use std::mem::zeroed;
use std::ptr::null;

const COMPUTE_STAGE: u32 = 0x800;
const TRANSFER_STAGE: u32 = 0x1000;
const BOTTOM_STAGE: u32 = 0x2000;
const SHADER_WRITE: u32 = 0x40;
const TRANSFER_READ: u32 = 0x800;
const TRANSFER_WRITE: u32 = 0x1000;
const UNDEFINED_LAYOUT: u32 = 0;
const TRANSFER_DST_LAYOUT: u32 = 7;
const PRESENT_LAYOUT: u32 = 1_000_001_002;
const COLOUR_ASPECT: u32 = 1;

struct Step {
    old: u32,
    new: u32,
    from: u32,
    to: u32,
    writes: u32,
    reads: u32,
}

pub fn copy(
    batch: &Batch,
    device: &Device,
    source: &Buffer,
    image: Handle,
    extent: Extent,
    acquired: Handle,
) -> Result<(), String> {
    batch.begin_commands()?;
    let cmd = batch.command();
    let barrier = MemoryBarrier {
        s_type: 46,
        p_next: null(),
        src_access_mask: SHADER_WRITE,
        dst_access_mask: TRANSFER_READ,
    };
    unsafe {
        vkCmdPipelineBarrier(
            cmd,
            COMPUTE_STAGE,
            TRANSFER_STAGE,
            0,
            1,
            &barrier,
            0,
            null(),
            0,
            null(),
        )
    };
    transition(
        cmd,
        image,
        Step {
            old: UNDEFINED_LAYOUT,
            new: TRANSFER_DST_LAYOUT,
            from: TRANSFER_STAGE,
            to: TRANSFER_STAGE,
            writes: 0,
            reads: TRANSFER_WRITE,
        },
    );
    copy_image(cmd, source.raw, image, extent);
    transition(
        cmd,
        image,
        Step {
            old: TRANSFER_DST_LAYOUT,
            new: PRESENT_LAYOUT,
            from: TRANSFER_STAGE,
            to: BOTTOM_STAGE,
            writes: TRANSFER_WRITE,
            reads: 0,
        },
    );
    check(unsafe { vkEndCommandBuffer(cmd) }, "record presentation")?;
    let submit = SubmitInfo {
        s_type: 4,
        wait_semaphore_count: 1,
        p_wait_semaphores: &acquired,
        p_wait_dst_stage_mask: &TRANSFER_STAGE,
        command_buffer_count: 1,
        p_command_buffers: &cmd,
        ..unsafe { zeroed() }
    };
    check(
        unsafe { vkQueueSubmit(device.queue, 1, &submit, 0) },
        "submit presentation",
    )?;
    check(
        unsafe { vkQueueWaitIdle(device.queue) },
        "wait for presentation copy",
    )
}

fn copy_image(cmd: Handle, source: Handle, image: Handle, extent: Extent) {
    let region = BufferImageCopy {
        image_subresource: ImageSubresourceLayers {
            aspect_mask: COLOUR_ASPECT,
            mip_level: 0,
            base_array_layer: 0,
            layer_count: 1,
        },
        image_extent: Extent3D {
            width: extent.width,
            height: extent.height,
            depth: 1,
        },
        ..unsafe { zeroed() }
    };
    unsafe { vkCmdCopyBufferToImage(cmd, source, image, TRANSFER_DST_LAYOUT, 1, &region) };
}

fn transition(cmd: Handle, image: Handle, step: Step) {
    let barrier = ImageMemoryBarrier {
        s_type: 45,
        old_layout: step.old,
        new_layout: step.new,
        src_access_mask: step.writes,
        dst_access_mask: step.reads,
        src_queue_family_index: u32::MAX,
        dst_queue_family_index: u32::MAX,
        image,
        subresource_range: ImageSubresourceRange {
            aspect_mask: COLOUR_ASPECT,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        },
        ..unsafe { zeroed() }
    };
    unsafe {
        vkCmdPipelineBarrier(
            cmd,
            step.from,
            step.to,
            0,
            0,
            null(),
            0,
            null(),
            1,
            &barrier,
        )
    };
}
