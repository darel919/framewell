use super::device::Device;
use super::ffi::*;
use super::memory::{Buffer, Image, colour, image_info};
use crate::diagnostics::resources::{Lease, STAGING};
use crate::render::gles::android::assets::Image as Texture;
use crate::render::grain::{GrainAtlas, LEVELS, TILE};
use crate::render::{Lut3d, Volume};
use std::mem::zeroed;
use std::ptr::null;

const LUT_FORMAT: u32 = 109;

pub struct Pixels {
    size: (usize, usize),
    depth: usize,
    format: u32,
    words: Vec<u32>,
}

impl Pixels {
    fn extent(&self) -> Extent3D {
        Extent3D {
            width: self.size.0 as u32,
            height: self.size.1 as u32,
            depth: self.depth as u32,
        }
    }
}

pub fn check_lut(device: &Device, lut: &Lut3d) -> Result<(), String> {
    let [width, height, depth] = Volume::of(lut).extent();
    device.validate_image(
        LUT_FORMAT,
        Extent3D {
            width: width as u32,
            height: height as u32,
            depth: depth as u32,
        },
    )
}

impl Texture for Pixels {
    fn source(size: (usize, usize), pixels: &[i32]) -> Result<Self, String> {
        if size.0.checked_mul(size.1) != Some(pixels.len()) {
            return Err("renderer.invalid: Invalid Vulkan image input size".into());
        }
        Ok(Self {
            size,
            depth: 1,
            format: 37,
            words: pixels.iter().map(|&x| x as u32).collect(),
        })
    }

    fn decoded(frame: &crate::compositor::Frame) -> Result<Self, String> {
        let size = (frame.width(), frame.height());
        let words = (0..size.1)
            .flat_map(|y| (0..size.0).flat_map(move |x| frame.pixel(x, y).map(f32::to_bits)))
            .collect();
        Ok(Self {
            size,
            depth: 1,
            format: 109,
            words,
        })
    }

    fn curve(table: &[f32; 256]) -> Result<Self, String> {
        Ok(Self {
            size: (256, 1),
            depth: 1,
            format: 100,
            words: table.map(f32::to_bits).to_vec(),
        })
    }

    fn grain(atlas: &GrainAtlas) -> Result<Self, String> {
        let words = atlas
            .bytes()
            .as_chunks::<3>()
            .0
            .iter()
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], 255]))
            .collect();
        Ok(Self {
            size: (TILE, TILE * LEVELS),
            depth: 1,
            format: 37,
            words,
        })
    }

    fn lut(lut: &Lut3d) -> Result<Self, String> {
        if !(2..=65).contains(&lut.size) || lut.rgb.len() != lut.size.pow(3) * 3 {
            return Err("renderer.invalid: Invalid LUT dimensions".into());
        }
        let volume = Volume::of(lut);
        let [width, height, depth] = volume.extent();
        let words = volume
            .texels(lut)
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[1], c[2], 1.0].map(f32::to_bits))
            .collect();
        Ok(Self {
            size: (width, height),
            depth,
            format: LUT_FORMAT,
            words,
        })
    }

    fn bind(&self, _: u32) {}
}

pub struct Upload {
    pub image: Image,
    staging: Buffer,
    _staging_lease: Lease,
    extent: Extent3D,
    format: u32,
}

impl Upload {
    pub fn new(device: &Device, pixels: &Pixels) -> Result<Self, String> {
        let extent = pixels.extent();
        device.validate_image(pixels.format, extent)?;
        let staging_bytes = 4 * pixels.words.len() as u64;
        let staging = Buffer::new(device, staging_bytes, 1, true)?;
        let info = image_info(extent, pixels.format);
        let mut image = Image::create(device.raw, &info)?;
        unsafe {
            let mut req = zeroed();
            vkGetImageMemoryRequirements(device.raw, image.raw, &mut req);
            image.memory = device.allocate(req, 1)?;
        }
        image.bind(pixels.format, null())?;
        Ok(Self {
            image,
            staging,
            _staging_lease: STAGING.acquire(staging_bytes),
            extent,
            format: pixels.format,
        })
    }

    pub fn fits(&self, pixels: &Pixels) -> bool {
        self.format == pixels.format
            && self.extent.width as usize == pixels.size.0
            && self.extent.height as usize == pixels.size.1
            && self.extent.depth as usize == pixels.depth
    }

    pub fn copy(&mut self, cmd: Handle, pixels: &Pixels) {
        self.staging.words().copy_from_slice(&pixels.words);
        unsafe {
            let mut barrier = ImageMemoryBarrier {
                s_type: 45,
                image: self.image.raw,
                subresource_range: colour(),
                src_queue_family_index: u32::MAX,
                dst_queue_family_index: u32::MAX,
                new_layout: 7,
                dst_access_mask: 0x1000,
                ..zeroed()
            };
            vkCmdPipelineBarrier(cmd, 1, 0x1000, 0, 0, null(), 0, null(), 1, &barrier);
            let copy = BufferImageCopy {
                image_subresource: ImageSubresourceLayers {
                    aspect_mask: 1,
                    layer_count: 1,
                    ..zeroed()
                },
                image_extent: self.extent,
                ..zeroed()
            };
            vkCmdCopyBufferToImage(cmd, self.staging.raw, self.image.raw, 7, 1, &copy);
            barrier.old_layout = 7;
            barrier.new_layout = 5;
            barrier.src_access_mask = 0x1000;
            barrier.dst_access_mask = 0x20;
            vkCmdPipelineBarrier(cmd, 0x1000, 0x800, 0, 0, null(), 0, null(), 1, &barrier);
        }
    }

    pub fn copy_out(&self, cmd: Handle, buffer: &Buffer) {
        unsafe {
            let barrier = ImageMemoryBarrier {
                s_type: 45,
                image: self.image.raw,
                subresource_range: colour(),
                src_access_mask: 0x20,
                dst_access_mask: 0x800,
                old_layout: 5,
                new_layout: 6,
                src_queue_family_index: u32::MAX,
                dst_queue_family_index: u32::MAX,
                ..zeroed()
            };
            vkCmdPipelineBarrier(cmd, 0x800, 0x1000, 0, 0, null(), 0, null(), 1, &barrier);
            let copy = BufferImageCopy {
                image_subresource: ImageSubresourceLayers {
                    aspect_mask: 1,
                    layer_count: 1,
                    ..zeroed()
                },
                image_extent: self.extent,
                ..zeroed()
            };
            vkCmdCopyImageToBuffer(cmd, self.image.raw, 6, buffer.raw, 1, &copy);
        }
    }
}
