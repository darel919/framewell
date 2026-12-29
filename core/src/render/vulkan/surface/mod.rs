pub(super) mod compose;
mod format;
mod preview;

use super::device::{Device, check};
use super::external::{AHardwareBuffer_describe, Description, import_image, properties};
use super::ffi::*;
use super::memory::{Image, colour};
use super::pipelines::{Pipelines, Values};
use crate::media::ndk::surface_video::Picture;
use crate::render::gles::android::uniforms::Uniforms;
use format::Format;
use std::ffi::c_void;
use std::mem::zeroed;
use std::ptr::{from_ref, null};

pub struct Sample {
    pub image: Image,
    extent: Extent3D,
    pub picture: Picture,
}

pub struct Program {
    pub pipelines: Pipelines,
    sampler: Sampler,
    format: Format,
    size: (u32, u32),
    pub descriptors: u32,
}

struct Sampler {
    device: Handle,
    conversion: Handle,
    raw: Handle,
}

impl Sample {
    pub fn import(
        device: &Device,
        picture: Picture,
        program: &mut Option<Program>,
    ) -> Result<Self, String> {
        let buffer = picture.image.buffer()?.as_ptr();
        let desc = describe(buffer, &picture)?;
        let extent = Extent3D {
            width: desc.width,
            height: desc.height,
            depth: 1,
        };
        let (props, reported) = properties(device.raw, buffer).map_err(|error| error.reason())?;
        let format = Format::select(device, reported, desc.format, picture.signal.depth)?;
        let program = match program {
            Some(program)
                if program.format == format && program.size == (desc.width, desc.height) =>
            {
                program
            }
            slot => slot.insert(Program::new(device, extent, format)?),
        };
        let chain = format.chain();
        let mut image = import_image(device.raw, buffer, extent, format.vk, props, chain.as_ref())?;
        let chain = SamplerYcbcrConversionInfo {
            s_type: 1_000_156_001,
            p_next: null(),
            conversion: program.sampler.conversion,
        };
        image.bind(format.vk, from_ref(&chain).cast())?;
        Ok(Self {
            image,
            extent,
            picture,
        })
    }

    pub fn uniforms(&self, values: &Values) {
        let signal = self.picture.signal;
        let region = signal.crop;
        values.quad(
            c"imageRegion",
            [
                region.left,
                region.top,
                region.right - region.left,
                region.bottom - region.top,
            ]
            .map(|v| v as f32),
        );
        values.triple(
            c"imageSizeRotation",
            [
                self.extent.width as f32,
                self.extent.height as f32,
                signal.rotation as f32,
            ],
        );
        let peak = if signal.depth == 10 { 1023.0 } else { 255.0 };
        let matrix = signal.matrix;
        let offset = matrix.rgb(0.0, 0.0, 0.0);
        let y = matrix.rgb(peak, 0.0, 0.0);
        let u = matrix.rgb(0.0, peak, 0.0);
        let v = matrix.rgb(0.0, 0.0, peak);
        for (i, name) in [c"yuvR", c"yuvG", c"yuvB"].into_iter().enumerate() {
            values.quad(
                name,
                [
                    y[i] - offset[i],
                    u[i] - offset[i],
                    v[i] - offset[i],
                    offset[i],
                ],
            );
        }
    }

    pub fn ownership(&self, cmd: Handle, family: u32, acquire: bool) {
        const FOREIGN: u32 = u32::MAX - 2;
        const GENERAL: u32 = 1;
        const READ_ONLY: u32 = 5;
        const READ: u32 = 0x20;
        const COMPUTE: u32 = 0x800;
        let (source, target, old, new, src_access, dst_access, src_stage, dst_stage) = if acquire {
            (FOREIGN, family, GENERAL, READ_ONLY, 0, READ, 1, COMPUTE)
        } else {
            (
                family, FOREIGN, READ_ONLY, GENERAL, READ, 0, COMPUTE, 0x2000,
            )
        };
        let barrier = ImageMemoryBarrier {
            s_type: 45,
            p_next: null(),
            src_access_mask: src_access,
            dst_access_mask: dst_access,
            old_layout: old,
            new_layout: new,
            src_queue_family_index: source,
            dst_queue_family_index: target,
            image: self.image.raw,
            subresource_range: colour(),
        };
        unsafe {
            vkCmdPipelineBarrier(
                cmd,
                src_stage,
                dst_stage,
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
}

fn describe(buffer: *const c_void, picture: &Picture) -> Result<Description, String> {
    let mut desc: Description = unsafe { zeroed() };
    unsafe { AHardwareBuffer_describe(buffer, &mut desc) };
    let crop = picture.signal.crop;
    if desc.layers != 1
        || desc.usage & 0x100 == 0
        || desc.usage & 0x4000 != 0
        || !valid_extent(desc.width, crop.right)
        || !valid_extent(desc.height, crop.bottom)
    {
        return Err(
            "renderer.unsupported: Unsupported decoder hardware buffer geometry or usage".into(),
        );
    }
    Ok(desc)
}

fn valid_extent(size: u32, end: i32) -> bool {
    (2..=16384).contains(&size) && size.is_multiple_of(2) && (end as u32) <= size
}

impl Program {
    fn new(device: &Device, extent: Extent3D, format: Format) -> Result<Self, String> {
        let descriptors = format.descriptor_count(device, extent)?;
        let sampler = Sampler::new(device.raw, format)?;
        let pipelines = Pipelines::for_surface(device.raw, &sampler.raw)?;
        Ok(Self {
            pipelines,
            sampler,
            format,
            size: (extent.width, extent.height),
            descriptors,
        })
    }
}

impl Sampler {
    fn new(device: Handle, format: Format) -> Result<Self, String> {
        let mut sampler = Self {
            device,
            conversion: 0,
            raw: 0,
        };
        let external = format.chain();
        let conversion = SamplerYcbcrConversionCreateInfo {
            s_type: 1_000_156_000,
            p_next: external
                .as_ref()
                .map_or(null(), |info| from_ref(info).cast()),
            format: format.vk,
            x_chroma_offset: 1,
            y_chroma_offset: 1,
            ..unsafe { zeroed() }
        };
        check(
            unsafe {
                vkCreateSamplerYcbcrConversion(device, &conversion, null(), &mut sampler.conversion)
            },
            "create the decoder YCbCr conversion",
        )?;
        let chain = SamplerYcbcrConversionInfo {
            s_type: 1_000_156_001,
            p_next: null(),
            conversion: sampler.conversion,
        };
        let info = SamplerCreateInfo {
            s_type: 31,
            p_next: from_ref(&chain).cast(),
            address_mode_u: 2,
            address_mode_v: 2,
            address_mode_w: 2,
            ..unsafe { zeroed() }
        };
        check(
            unsafe { vkCreateSampler(device, &info, null(), &mut sampler.raw) },
            "create the decoder sampler",
        )?;
        Ok(sampler)
    }
}

impl Drop for Sampler {
    fn drop(&mut self) {
        unsafe { vkDestroySampler(self.device, self.raw, null()) };
        unsafe { vkDestroySamplerYcbcrConversion(self.device, self.conversion, null()) };
    }
}
