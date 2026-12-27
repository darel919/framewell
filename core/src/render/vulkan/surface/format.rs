use super::super::device::{Device, check};
use super::super::ffi::*;
use crate::render::surface_policy::{external_depth, matches_depth};
use std::mem::zeroed;
use std::ptr::{from_mut, from_ref, null, null_mut};

pub const HARDWARE_BUFFER: u32 = 0x400;
pub const SAMPLED: u32 = 4;

const SAMPLE_MIDPOINT: u32 = 1 | 0x20000;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Format {
    pub vk: u32,
    pub external: u64,
}

impl Format {
    pub fn select(
        device: &Device,
        reported: AndroidHardwareBufferFormatPropertiesANDROID,
        android_format: u32,
        depth: u8,
    ) -> Result<Self, String> {
        if matches_depth(reported.format, depth) {
            return Ok(Self {
                vk: reported.format,
                external: 0,
            });
        }
        if reported.format == 0
            && reported.external_format != 0
            && external_depth(android_format, depth)
            && reported.format_features & SAMPLE_MIDPOINT == SAMPLE_MIDPOINT
            && (1..=32).contains(&device.external_descriptors)
        {
            return Ok(Self {
                vk: 0,
                external: reported.external_format,
            });
        }
        Err("renderer.failed: Hardware buffer has no confirmed sampleable 4:2:0 format at the expected depth".into())
    }

    pub fn chain(self) -> Option<ExternalFormatANDROID> {
        (self.external != 0).then_some(ExternalFormatANDROID {
            s_type: 1_000_129_005,
            p_next: null_mut(),
            external_format: self.external,
        })
    }

    pub fn descriptor_count(self, device: &Device, extent: Extent3D) -> Result<u32, String> {
        if self.external != 0 {
            Ok(device.external_descriptors)
        } else {
            descriptors(device, self.vk, extent)
        }
    }
}

fn descriptors(device: &Device, format: u32, extent: Extent3D) -> Result<u32, String> {
    let mut support: FormatProperties = unsafe { zeroed() };
    unsafe { vkGetPhysicalDeviceFormatProperties(device.adapter.physical, format, &mut support) };
    if support.optimal_tiling_features & SAMPLE_MIDPOINT != SAMPLE_MIDPOINT {
        return Err(
            "renderer.unsupported: Vulkan cannot sample midpoint chroma in the decoder format"
                .into(),
        );
    }
    let handle = ExternalImageFormatInfo {
        s_type: 1_000_071_000,
        p_next: null(),
        handle_type: HARDWARE_BUFFER,
    };
    let info = PhysicalDeviceImageFormatInfo2 {
        s_type: 1_000_059_004,
        p_next: from_ref(&handle).cast(),
        format,
        type_: 1,
        tiling: 0,
        usage: SAMPLED,
        flags: 0,
    };
    let mut conversion = YcbcrImageFormatProperties {
        s_type: 1_000_156_005,
        p_next: null_mut(),
        descriptor_count: 0,
    };
    let mut external = ExternalImageFormatProperties {
        s_type: 1_000_071_001,
        p_next: from_mut(&mut conversion).cast(),
        features: 0,
        export_from_imported_handle_types: 0,
        compatible_handle_types: 0,
    };
    let mut props = ImageFormatProperties2 {
        s_type: 1_000_059_003,
        p_next: from_mut(&mut external).cast(),
        ..unsafe { zeroed() }
    };
    check(
        unsafe {
            vkGetPhysicalDeviceImageFormatProperties2(device.adapter.physical, &info, &mut props)
        },
        "query sampled decoder format",
    )?;
    const IMPORTABLE: u32 = 4;
    if external.features & IMPORTABLE == 0
        || props.max_extent.width < extent.width
        || props.max_extent.height < extent.height
        || !(1..=32).contains(&conversion.descriptor_count)
    {
        return Err(
            "renderer.unsupported: Vulkan cannot import and sample the decoder format at this size"
                .into(),
        );
    }
    Ok(conversion.descriptor_count)
}
