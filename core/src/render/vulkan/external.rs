use super::device::{Adapter, check};
use super::ffi::*;
use super::memory::{Image, image_info};
use std::ffi::{CStr, c_void};
use std::mem::zeroed;
use std::ptr::{from_mut, from_ref, null, null_mut};

const EXTENSION: &CStr = c"VK_ANDROID_external_memory_android_hardware_buffer";
const FOREIGN: &CStr = c"VK_EXT_queue_family_foreign";
pub(super) const SWAPCHAIN_COLOUR: &CStr = c"VK_EXT_swapchain_colorspace";

#[repr(C)]
pub(super) struct Description {
    pub width: u32,
    pub height: u32,
    pub layers: u32,
    pub format: u32,
    pub usage: u64,
    stride: u32,
    reserved: u32,
    reserved64: u64,
}

#[link(name = "android")]
unsafe extern "C" {
    pub(super) fn AHardwareBuffer_describe(buffer: *const c_void, desc: *mut Description);
    fn AHardwareBuffer_allocate(desc: *const Description, buffer: *mut *mut c_void) -> i32;
    fn AHardwareBuffer_release(buffer: *mut c_void);
}

struct Trial {
    device: Handle,
    buffer: *mut c_void,
    conversion: Handle,
    sampler: Handle,
}

pub enum ZeroCopyError {
    Absent(&'static str),
    Failed(String),
}

impl ZeroCopyError {
    pub(super) fn reason(self) -> String {
        match self {
            Self::Absent(reason) => reason.into(),
            Self::Failed(reason) => reason,
        }
    }
}

const ITU_FULL: u32 = 0;
const ITU_NARROW: u32 = 1;

pub(super) fn effective_range(suggested: u32, source_full_range: Option<bool>) -> u32 {
    match source_full_range {
        Some(true) => ITU_FULL,
        Some(false) => ITU_NARROW,
        None => suggested,
    }
}

pub fn probe(adapter: &Adapter) -> Result<(), ZeroCopyError> {
    probe_range(adapter, Some(true))?;
    probe_range(adapter, Some(false))
}

fn probe_range(adapter: &Adapter, full_range: Option<bool>) -> Result<(), ZeroCopyError> {
    let (device, _) = optional_device(adapter, &[])?;
    let mut trial = Trial {
        device,
        buffer: null_mut(),
        sampler: 0,
        conversion: 0,
    };
    let desc = Description {
        width: 64,
        height: 64,
        layers: 1,
        format: 0x23,
        usage: 0x100,
        stride: 0,
        reserved: 0,
        reserved64: 0,
    };
    check(
        unsafe { AHardwareBuffer_allocate(&desc, &mut trial.buffer) },
        "YUV allocation",
    )
    .map_err(ZeroCopyError::Failed)?;
    let (properties, format) = properties(trial.device, trial.buffer)?;
    if format.external_format == 0 {
        return Err(ZeroCopyError::Absent(
            "renderer.unsupported: no external YCbCr format for the buffer",
        ));
    }
    let external = ExternalFormatANDROID {
        s_type: 1000129005,
        p_next: null_mut(),
        external_format: format.external_format,
    };
    let extent = Extent3D {
        width: desc.width,
        height: desc.height,
        depth: 1,
    };
    let mut image = import_image(
        trial.device,
        trial.buffer,
        extent,
        0,
        properties,
        Some(&external),
    )
    .map_err(ZeroCopyError::Failed)?;
    trial
        .sample(&mut image, format, &external, full_range)
        .map_err(ZeroCopyError::Failed)
}

pub(super) fn advertises(gpu: Handle, name: &CStr) -> bool {
    device_extensions(gpu).is_ok_and(|extensions| named(&extensions, name))
}

pub(super) fn instance_advertises(name: &CStr) -> bool {
    instance_extensions().is_ok_and(|extensions| named(&extensions, name))
}

fn named(extensions: &[Extension], name: &CStr) -> bool {
    extensions.iter().any(|extension| {
        extension
            .name
            .iter()
            .map(|&byte| byte as u8)
            .zip(name.to_bytes_with_nul())
            .all(|(actual, &expected)| actual == expected)
    })
}

fn instance_extensions() -> Result<Vec<Extension>, String> {
    let mut count = 0;
    check(
        unsafe { vkEnumerateInstanceExtensionProperties(null(), &mut count, null_mut()) },
        "instance extensions",
    )?;
    let mut extensions: Vec<Extension> = vec![unsafe { zeroed() }; count as usize];
    check(
        unsafe {
            vkEnumerateInstanceExtensionProperties(null(), &mut count, extensions.as_mut_ptr())
        },
        "instance extensions",
    )?;
    Ok(extensions)
}

fn device_extensions(gpu: Handle) -> Result<Vec<Extension>, ZeroCopyError> {
    let mut count = 0;
    unsafe {
        check(
            vkEnumerateDeviceExtensionProperties(gpu, null(), &mut count, null_mut()),
            "extensions",
        )
        .map_err(ZeroCopyError::Failed)?;
        let mut extensions = vec![zeroed(); count as usize];
        check(
            vkEnumerateDeviceExtensionProperties(gpu, null(), &mut count, extensions.as_mut_ptr()),
            "extensions",
        )
        .map_err(ZeroCopyError::Failed)?;
        Ok(extensions)
    }
}

pub(super) fn optional_device(
    adapter: &Adapter,
    required: &[*const i8],
) -> Result<(Handle, u32), ZeroCopyError> {
    let gpu = adapter.physical;
    let extensions = device_extensions(gpu)?;
    let advertised = |name: &CStr| {
        extensions.iter().any(|extension| {
            extension
                .name
                .iter()
                .map(|&byte| byte as u8)
                .zip(name.to_bytes_with_nul())
                .all(|(actual, &expected)| actual == expected)
        })
    };
    if !advertised(EXTENSION) || !advertised(FOREIGN) {
        return Err(ZeroCopyError::Absent(
            "renderer.unsupported: hardware buffer or foreign queue extension absent",
        ));
    }
    let mut yuv = PhysicalDeviceSamplerYcbcrConversionFeatures {
        s_type: 1_000_156_004,
        p_next: null_mut(),
        sampler_ycbcr_conversion: 0,
    };
    let mut features = PhysicalDeviceFeatures2 {
        s_type: 1_000_059_000,
        p_next: from_mut(&mut yuv).cast(),
        features: [0; 55],
    };
    unsafe { vkGetPhysicalDeviceFeatures2(gpu, &mut features) };
    if yuv.sampler_ycbcr_conversion == 0 {
        return Err(ZeroCopyError::Absent(
            "renderer.unsupported: YCbCr sampler conversion absent",
        ));
    }
    let descriptor_limit = if advertised(c"VK_KHR_maintenance6") {
        external_descriptors(gpu)
    } else {
        0
    };
    let mut names = required.to_vec();
    names.extend([
        EXTENSION.as_ptr().cast::<i8>(),
        FOREIGN.as_ptr().cast::<i8>(),
    ]);
    let raw = adapter
        .create(&names, from_ref(&yuv).cast())
        .map_err(ZeroCopyError::Failed)?;
    Ok((raw, descriptor_limit))
}

fn external_descriptors(gpu: Handle) -> u32 {
    let mut maintenance = Maintenance6Properties {
        s_type: 1_000_545_001,
        ..unsafe { zeroed() }
    };
    let mut properties = PhysicalDeviceProperties2 {
        s_type: 1_000_059_001,
        p_next: from_mut(&mut maintenance).cast(),
        ..unsafe { zeroed() }
    };
    unsafe { vkGetPhysicalDeviceProperties2(gpu, &mut properties) };
    maintenance.max_combined_image_sampler_descriptor_count
}

type PropertiesFn =
    unsafe extern "C" fn(Handle, *const c_void, *mut AndroidHardwareBufferPropertiesANDROID) -> i32;

pub(super) fn properties(
    device: Handle,
    buffer: *const c_void,
) -> Result<
    (
        AndroidHardwareBufferPropertiesANDROID,
        AndroidHardwareBufferFormatPropertiesANDROID,
    ),
    ZeroCopyError,
> {
    let name = c"vkGetAndroidHardwareBufferPropertiesANDROID";
    let address = unsafe { vkGetDeviceProcAddr(device, name.as_ptr().cast()) };
    if address.is_null() {
        return Err(ZeroCopyError::Absent(
            "renderer.unsupported: hardware buffer query absent",
        ));
    }
    let query = unsafe { std::mem::transmute::<*const c_void, PropertiesFn>(address) };
    let mut format = AndroidHardwareBufferFormatPropertiesANDROID {
        s_type: 1_000_129_002,
        ..unsafe { zeroed() }
    };
    let mut props = AndroidHardwareBufferPropertiesANDROID {
        s_type: 1_000_129_001,
        p_next: from_mut(&mut format).cast(),
        allocation_size: 0,
        memory_type_bits: 0,
    };
    check(
        unsafe { query(device, buffer, &mut props) },
        "hardware buffer properties",
    )
    .map_err(ZeroCopyError::Failed)?;
    if props.memory_type_bits == 0 || props.allocation_size == 0 {
        return Err(ZeroCopyError::Absent(
            "renderer.unsupported: no compatible hardware buffer memory",
        ));
    }
    props.p_next = null_mut();
    Ok((props, format))
}

pub(super) fn import_image(
    device: Handle,
    buffer: *mut c_void,
    extent: Extent3D,
    format: u32,
    props: AndroidHardwareBufferPropertiesANDROID,
    external: Option<&ExternalFormatANDROID>,
) -> Result<Image, String> {
    let chain = ExternalMemoryImageCreateInfo {
        s_type: 1_000_072_001,
        p_next: external.map_or(null(), |info| from_ref(info).cast()),
        handle_types: 0x400,
    };
    let mut info = image_info(extent, format);
    info.usage = 4;
    info.p_next = from_ref(&chain).cast();
    let mut image = Image::create(device, &info)?;
    let dedicated = MemoryDedicatedAllocateInfo {
        s_type: 1_000_127_001,
        p_next: null(),
        image: image.raw,
        buffer: 0,
    };
    let import = ImportAndroidHardwareBufferInfoANDROID {
        s_type: 1_000_129_003,
        p_next: from_ref(&dedicated).cast(),
        buffer,
    };
    let allocation = MemoryAllocateInfo {
        s_type: 5,
        p_next: from_ref(&import).cast(),
        allocation_size: props.allocation_size,
        memory_type_index: props.memory_type_bits.trailing_zeros(),
    };
    check(
        unsafe { vkAllocateMemory(device, &allocation, null(), &mut image.memory) },
        "import the hardware buffer",
    )?;
    Ok(image)
}

impl Trial {
    fn sample(
        &mut self,
        image: &mut Image,
        format: AndroidHardwareBufferFormatPropertiesANDROID,
        external: &ExternalFormatANDROID,
        full_range: Option<bool>,
    ) -> Result<(), String> {
        unsafe {
            let conversion = SamplerYcbcrConversionCreateInfo {
                s_type: 1000156000,
                p_next: from_ref(external).cast(),
                ycbcr_model: format.suggested_ycbcr_model,
                ycbcr_range: effective_range(format.suggested_ycbcr_range, full_range),
                x_chroma_offset: format.suggested_xchroma_offset,
                y_chroma_offset: format.suggested_ychroma_offset,
                components: format.sampler_ycbcr_conversion_components,
                ..zeroed()
            };
            check(
                vkCreateSamplerYcbcrConversion(
                    self.device,
                    &conversion,
                    null(),
                    &mut self.conversion,
                ),
                "YCbCr conversion",
            )?;
            let chain = SamplerYcbcrConversionInfo {
                s_type: 1000156001,
                p_next: null(),
                conversion: self.conversion,
            };
            image.bind(0, from_ref(&chain).cast())?;
            let sampler = SamplerCreateInfo {
                s_type: 31,
                p_next: from_ref(&chain).cast(),
                address_mode_u: 2,
                address_mode_v: 2,
                address_mode_w: 2,
                ..zeroed()
            };
            check(
                vkCreateSampler(self.device, &sampler, null(), &mut self.sampler),
                "YCbCr sampler",
            )
        }
    }
}

impl Drop for Trial {
    fn drop(&mut self) {
        unsafe {
            vkDestroySampler(self.device, self.sampler, null());
            vkDestroySamplerYcbcrConversion(self.device, self.conversion, null());
            vkDestroyDevice(self.device, null());
            if !self.buffer.is_null() {
                AHardwareBuffer_release(self.buffer);
            }
        }
    }
}
