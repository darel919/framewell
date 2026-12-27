use super::device::{Device, check};
use super::ffi::*;
use std::mem::zeroed;
use std::ptr::{null, null_mut};

pub struct Buffer {
    device: Handle,
    pub raw: Handle,
    memory: Handle,
    size: u64,
    mapped: *mut u32,
}

impl Buffer {
    pub fn new(device: &Device, size: u64, usage: u32, host: bool) -> Result<Self, String> {
        let d = device.raw;
        let mut buffer = Self {
            device: d,
            raw: 0,
            memory: 0,
            size,
            mapped: null_mut(),
        };
        unsafe {
            let info = BufferCreateInfo {
                s_type: 12,
                size,
                usage,
                ..zeroed()
            };
            check(
                vkCreateBuffer(d, &info, null(), &mut buffer.raw),
                "create buffer",
            )?;
            let mut req = zeroed();
            vkGetBufferMemoryRequirements(d, buffer.raw, &mut req);
            buffer.memory = device.allocate(req, if host { 6 } else { 1 })?;
            check(
                vkBindBufferMemory(d, buffer.raw, buffer.memory, 0),
                "bind buffer",
            )?;
            if host {
                let mut ptr = null_mut();
                check(vkMapMemory(d, buffer.memory, 0, size, 0, &mut ptr), "map")?;
                buffer.mapped = ptr.cast();
            }
        }
        Ok(buffer)
    }

    pub fn words(&mut self) -> &mut [u32] {
        assert!(!self.mapped.is_null());
        unsafe { std::slice::from_raw_parts_mut(self.mapped, self.size as usize / 4) }
    }

    pub fn info(&self) -> DescriptorBufferInfo {
        DescriptorBufferInfo {
            buffer: self.raw,
            offset: 0,
            range_: self.size,
        }
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe {
            if !self.mapped.is_null() {
                vkUnmapMemory(self.device, self.memory);
            }
            vkDestroyBuffer(self.device, self.raw, null());
            vkFreeMemory(self.device, self.memory, null());
        }
    }
}

pub struct Image {
    pub device: Handle,
    pub raw: Handle,
    pub memory: Handle,
    pub view: Handle,
    view_type: u32,
}

impl Image {
    pub fn create(device: Handle, info: &ImageCreateInfo) -> Result<Self, String> {
        let mut raw = 0;
        check(
            unsafe { vkCreateImage(device, info, null(), &mut raw) },
            "image",
        )?;
        let view_type = if info.image_type == IMAGE_TYPE_3D {
            VIEW_TYPE_3D
        } else {
            VIEW_TYPE_2D
        };
        Ok(Self {
            device,
            raw,
            memory: 0,
            view: 0,
            view_type,
        })
    }

    pub fn bind(&mut self, format: u32, chain: *const std::ffi::c_void) -> Result<(), String> {
        unsafe {
            check(
                vkBindImageMemory(self.device, self.raw, self.memory, 0),
                "bind image",
            )?;
            let info = ImageViewCreateInfo {
                s_type: 15,
                p_next: chain,
                image: self.raw,
                view_type: self.view_type,
                format,
                subresource_range: colour(),
                ..zeroed()
            };
            check(
                vkCreateImageView(self.device, &info, null(), &mut self.view),
                "image view",
            )
        }
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        unsafe {
            vkDestroyImageView(self.device, self.view, null());
            vkDestroyImage(self.device, self.raw, null());
            vkFreeMemory(self.device, self.memory, null());
        }
    }
}

pub fn colour() -> ImageSubresourceRange {
    ImageSubresourceRange {
        aspect_mask: 1,
        base_mip_level: 0,
        level_count: 1,
        base_array_layer: 0,
        layer_count: 1,
    }
}

const IMAGE_TYPE_2D: u32 = 1;
const IMAGE_TYPE_3D: u32 = 2;
const VIEW_TYPE_2D: u32 = 1;
const VIEW_TYPE_3D: u32 = 2;

pub fn image_type(extent: Extent3D) -> u32 {
    if extent.depth > 1 {
        IMAGE_TYPE_3D
    } else {
        IMAGE_TYPE_2D
    }
}

pub fn image_info(extent: Extent3D, format: u32) -> ImageCreateInfo {
    ImageCreateInfo {
        s_type: 14,
        image_type: image_type(extent),
        format,
        extent,
        mip_levels: 1,
        array_layers: 1,
        samples: 1,
        usage: 7,
        ..unsafe { zeroed() }
    }
}
