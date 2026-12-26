use super::device::{Adapter, check};
use super::ffi::*;
use super::memory::{Image, image_info};
use std::ffi::{CStr, c_void};
use std::mem::zeroed;
use std::ptr::{from_mut, from_ref, null, null_mut};

const EXTENSION: &CStr = c"VK_ANDROID_external_memory_android_hardware_buffer";
const FOREIGN: &CStr = c"VK_EXT_queue_family_foreign";

#[repr(C)]
struct Description {
    width: u32,
    height: u32,
    layers: u32,
    format: u32,
    usage: u64,
    stride: u32,
    reserved: u32,
    reserved64: u64,
}

#[link(name = "android")]
unsafe extern "C" {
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

pub fn probe(adapter: &Adapter) -> Result<(), ZeroCopyError> {
    let device = optional_device(adapter)?;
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
    let (properties, format) = trial.properties()?;
    let external = ExternalFormatANDROID {
        s_type: 1000129005,
        p_next: null_mut(),
        external_format: format.external_format,
    };
    let mut image = trial
        .import(properties, &external)
        .map_err(ZeroCopyError::Failed)?;
    trial
        .sample(&mut image, format, &external)
        .map_err(ZeroCopyError::Failed)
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

fn optional_device(adapter: &Adapter) -> Result<Handle, ZeroCopyError> {
    let gpu = adapter.physical;
    let extensions = device_extensions(gpu)?;
    unsafe {
        let advertised = |name: &CStr| {
            extensions
                .iter()
                .any(|e| CStr::from_ptr(e.name.as_ptr().cast()) == name)
        };
        if !advertised(EXTENSION) {
            return Err(ZeroCopyError::Absent("hardware buffer extension absent"));
        }
        let mut yuv = PhysicalDeviceSamplerYcbcrConversionFeatures {
            s_type: 1000156004,
            ..zeroed()
        };
        let mut features = PhysicalDeviceFeatures2 {
            s_type: 1000059000,
            p_next: from_mut(&mut yuv).cast(),
            ..zeroed()
        };
        vkGetPhysicalDeviceFeatures2(gpu, &mut features);
        if yuv.sampler_ycbcr_conversion == 0 {
            return Err(ZeroCopyError::Absent("YCbCr sampler conversion absent"));
        }
        let mut names: Vec<*const i8> = vec![EXTENSION.as_ptr().cast()];
        if advertised(FOREIGN) {
            names.push(FOREIGN.as_ptr().cast());
        }
        adapter
            .create(&names, from_ref(&yuv).cast())
            .map_err(ZeroCopyError::Failed)
    }
}

type PropertiesFn =
    unsafe extern "C" fn(Handle, *mut c_void, *mut AndroidHardwareBufferPropertiesANDROID) -> i32;

impl Trial {
    fn properties(
        &self,
    ) -> Result<
        (
            AndroidHardwareBufferPropertiesANDROID,
            AndroidHardwareBufferFormatPropertiesANDROID,
        ),
        ZeroCopyError,
    > {
        unsafe {
            let name = c"vkGetAndroidHardwareBufferPropertiesANDROID";
            let address = vkGetDeviceProcAddr(self.device, name.as_ptr().cast());
            if address.is_null() {
                return Err(ZeroCopyError::Absent("hardware buffer query absent"));
            }
            let query = std::mem::transmute::<*const c_void, PropertiesFn>(address);
            let mut format = AndroidHardwareBufferFormatPropertiesANDROID {
                s_type: 1000129002,
                ..zeroed()
            };
            let mut props = AndroidHardwareBufferPropertiesANDROID {
                s_type: 1000129001,
                p_next: from_mut(&mut format).cast(),
                ..zeroed()
            };
            check(
                query(self.device, self.buffer, &mut props),
                "hardware buffer properties",
            )
            .map_err(ZeroCopyError::Failed)?;
            if format.external_format == 0 || props.memory_type_bits == 0 {
                return Err(ZeroCopyError::Absent(
                    "no external YCbCr format for the buffer",
                ));
            }
            props.p_next = null_mut();
            Ok((props, format))
        }
    }

    fn import(
        &self,
        props: AndroidHardwareBufferPropertiesANDROID,
        external: &ExternalFormatANDROID,
    ) -> Result<Image, String> {
        let chain = ExternalMemoryImageCreateInfo {
            s_type: 1000072001,
            p_next: from_ref(external).cast(),
            handle_types: 0x400,
        };
        let mut info = image_info(
            Extent3D {
                width: 64,
                height: 64,
                depth: 1,
            },
            0,
        );
        info.usage = 4;
        info.p_next = from_ref(&chain).cast();
        let mut image = Image::create(self.device, &info)?;
        let dedicated = MemoryDedicatedAllocateInfo {
            s_type: 1000127001,
            p_next: null(),
            image: image.raw,
            buffer: 0,
        };
        let import = ImportAndroidHardwareBufferInfoANDROID {
            s_type: 1000129003,
            p_next: from_ref(&dedicated).cast(),
            buffer: self.buffer,
        };
        let allocation = MemoryAllocateInfo {
            s_type: 5,
            p_next: from_ref(&import).cast(),
            allocation_size: props.allocation_size,
            memory_type_index: props.memory_type_bits.trailing_zeros(),
        };
        check(
            unsafe { vkAllocateMemory(self.device, &allocation, null(), &mut image.memory) },
            "import",
        )?;
        Ok(image)
    }

    fn sample(
        &mut self,
        image: &mut Image,
        format: AndroidHardwareBufferFormatPropertiesANDROID,
        external: &ExternalFormatANDROID,
    ) -> Result<(), String> {
        unsafe {
            let conversion = SamplerYcbcrConversionCreateInfo {
                s_type: 1000156000,
                p_next: from_ref(external).cast(),
                ycbcr_model: format.suggested_ycbcr_model,
                ycbcr_range: format.suggested_ycbcr_range,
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
