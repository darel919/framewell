use super::external;
use super::ffi::*;
use super::memory::image_type;
use super::{API_VERSION, FEATURES};
use std::ffi::c_void;
use std::mem::zeroed;
use std::ptr::{null, null_mut};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};

pub fn check(code: i32, operation: &str) -> Result<(), String> {
    if code == 0 {
        Ok(())
    } else {
        Err(format!(
            "renderer.failed: Vulkan {operation} failed ({code})"
        ))
    }
}

// Offsets into Properties.rest, which starts at byte 16 of VkPhysicalDeviceProperties; the crate has no full Vulkan header.
const TIMESTAMP_COMPUTE_AND_GRAPHICS: usize = 700;
const TIMESTAMP_PERIOD: usize = 704;

#[derive(Clone, Copy)]
pub struct TimestampClock {
    pub period_ns: f32,
    pub valid_bits: u32,
}

pub struct Adapter {
    pub(super) instance: Handle,
    pub physical: Handle,
    pub identity: [u32; 4],
    pub family: u32,
    pub clock: Option<TimestampClock>,
}

impl Adapter {
    pub fn discover() -> Result<Self, String> {
        Self::discover_with(&[])
    }

    fn discover_with(extensions: &[*const i8]) -> Result<Self, String> {
        let mut adapter = Self {
            instance: 0,
            physical: 0,
            identity: [0; 4],
            family: 0,
            clock: None,
        };
        unsafe {
            let app = ApplicationInfo {
                s_type: 0,
                api_version: API_VERSION,
                ..zeroed()
            };
            let info = InstanceCreateInfo {
                s_type: 1,
                p_application_info: &app,
                enabled_extension_count: extensions.len() as u32,
                pp_enabled_extension_names: extensions.as_ptr(),
                ..zeroed()
            };
            check(
                vkCreateInstance(&info, null(), &mut adapter.instance),
                "instance",
            )?;
            let mut count = 0;
            check(
                vkEnumeratePhysicalDevices(adapter.instance, &mut count, null_mut()),
                "enumerate",
            )?;
            let mut devices = vec![0; count as usize];
            check(
                vkEnumeratePhysicalDevices(adapter.instance, &mut count, devices.as_mut_ptr()),
                "enumerate",
            )?;
            for physical in devices.into_iter().take(count as usize) {
                let mut p = zeroed();
                vkGetPhysicalDeviceProperties(physical, &mut p);
                if let Some((family, valid_bits)) =
                    compute_family(physical).filter(|_| p.api >= API_VERSION)
                {
                    adapter.physical = physical;
                    adapter.family = family;
                    adapter.identity = [p.vendor, p.device, p.driver, p.api];
                    adapter.clock = timestamp_clock(&p, valid_bits);
                    return Ok(adapter);
                }
            }
        }
        Err("renderer.unavailable: No Vulkan 1.1 compute device".into())
    }

    pub fn create(&self, extensions: &[*const i8], chain: *const c_void) -> Result<Handle, String> {
        let priority = 1.0;
        let mut device = 0;
        unsafe {
            let queue = DeviceQueueCreateInfo {
                s_type: 2,
                queue_family_index: self.family,
                queue_count: 1,
                p_queue_priorities: &priority,
                ..zeroed()
            };
            let info = DeviceCreateInfo {
                s_type: 3,
                p_next: chain,
                queue_create_info_count: 1,
                p_queue_create_infos: &queue,
                enabled_extension_count: extensions.len() as u32,
                pp_enabled_extension_names: extensions.as_ptr(),
                p_enabled_features: &FEATURES,
                ..zeroed()
            };
            check(
                vkCreateDevice(self.physical, &info, null(), &mut device),
                "device",
            )?;
        }
        Ok(device)
    }
}

fn compute_family(physical: Handle) -> Option<(u32, u32)> {
    let mut count = 0;
    unsafe {
        vkGetPhysicalDeviceQueueFamilyProperties(physical, &mut count, null_mut());
        let mut families = vec![zeroed(); count as usize];
        vkGetPhysicalDeviceQueueFamilyProperties(physical, &mut count, families.as_mut_ptr());
        let index = families
            .iter()
            .position(|q| q.queue_flags & 2 != 0 && q.queue_count > 0)?;
        Some((index as u32, families[index].timestamp_valid_bits))
    }
}

fn timestamp_clock(props: &Properties, valid_bits: u32) -> Option<TimestampClock> {
    let supported = u32::from_ne_bytes(limit_word(props, TIMESTAMP_COMPUTE_AND_GRAPHICS)) != 0;
    let period_ns = f32::from_ne_bytes(limit_word(props, TIMESTAMP_PERIOD));
    (supported && (1..=64).contains(&valid_bits) && period_ns.is_finite() && period_ns > 0.0)
        .then_some(TimestampClock {
            period_ns,
            valid_bits,
        })
}

fn limit_word(props: &Properties, offset: usize) -> [u8; 4] {
    let mut word = [0; 4];
    word.copy_from_slice(&props.rest[offset..offset + 4]);
    word
}

impl Drop for Adapter {
    fn drop(&mut self) {
        if self.instance != 0 {
            unsafe { vkDestroyInstance(self.instance, null()) };
        }
    }
}

pub struct Device {
    pub raw: Handle,
    pub adapter: Arc<Adapter>,
    pub queue: Handle,
    memory: PhysicalDeviceMemoryProperties,
    pub surface_decode: bool,
    pub external_descriptors: u32,
    pub display_timing: bool,
    pub shared_memory: bool,
    lifetime: Arc<Lifetime>,
}

pub(super) struct Lifetime {
    raw: Handle,
    _adapter: Arc<Adapter>,
    queue: Mutex<()>,
}

impl Lifetime {
    pub(super) fn queue_lock(&self) -> Result<MutexGuard<'_, ()>, String> {
        self.queue
            .lock()
            .map_err(|_| "renderer.unavailable: Vulkan queue synchronization is unavailable".into())
    }

    pub(super) fn try_queue_lock(&self) -> Result<MutexGuard<'_, ()>, String> {
        match self.queue.try_lock() {
            Ok(guard) => Ok(guard),
            Err(TryLockError::WouldBlock) => Err("renderer.busy: Vulkan queue is busy".into()),
            Err(TryLockError::Poisoned(_)) => {
                Err("renderer.unavailable: Vulkan queue synchronization is unavailable".into())
            }
        }
    }
}

impl Device {
    pub fn open() -> Result<Self, String> {
        Self::open_with_surface(false)
    }

    pub fn open_with_surface(requested: bool) -> Result<Self, String> {
        Self::create(Adapter::discover()?, requested, &[])
    }

    pub(super) fn open_presenting(requested: bool) -> Result<Self, String> {
        let mut instance = vec![
            c"VK_KHR_surface".as_ptr().cast::<i8>(),
            c"VK_KHR_android_surface".as_ptr().cast::<i8>(),
        ];
        if external::instance_advertises(external::SWAPCHAIN_COLOUR) {
            instance.push(external::SWAPCHAIN_COLOUR.as_ptr().cast::<i8>());
        }
        let adapter = Adapter::discover_with(&instance)?;
        let display_timing = external::advertises(adapter.physical, c"VK_GOOGLE_display_timing");
        let mut extensions = vec![c"VK_KHR_swapchain".as_ptr().cast::<i8>()];
        if display_timing {
            extensions.push(c"VK_GOOGLE_display_timing".as_ptr().cast::<i8>());
        }
        let mut device = Self::create(adapter, requested, &extensions)?;
        device.display_timing = display_timing;
        Ok(device)
    }

    fn create(adapter: Adapter, requested: bool, extensions: &[*const i8]) -> Result<Self, String> {
        let shared_memory = external::advertises(adapter.physical, c"VK_KHR_external_memory_fd")
            && external::advertises(adapter.physical, c"VK_KHR_external_semaphore_fd");
        let mut enabled = extensions.to_vec();
        if shared_memory {
            enabled.extend([
                c"VK_KHR_external_memory_fd".as_ptr().cast::<i8>(),
                c"VK_KHR_external_semaphore_fd".as_ptr().cast::<i8>(),
            ]);
        }
        let extensions = enabled.as_slice();
        let (raw, surface_decode, external_descriptors) = if requested {
            match external::optional_device(&adapter, extensions) {
                Ok((raw, descriptors)) => (raw, true, descriptors),
                Err(error) => {
                    crate::trace::decode_fallback(&error.reason());
                    (adapter.create(extensions, null())?, false, 0)
                }
            }
        } else {
            (adapter.create(extensions, null())?, false, 0)
        };
        let mut queue = 0;
        let adapter = Arc::new(adapter);
        unsafe {
            let mut memory = zeroed();
            vkGetPhysicalDeviceMemoryProperties(adapter.physical, &mut memory);
            vkGetDeviceQueue(raw, adapter.family, 0, &mut queue);
            Ok(Self {
                raw,
                adapter: Arc::clone(&adapter),
                queue,
                memory,
                surface_decode,
                external_descriptors,
                display_timing: false,
                shared_memory,
                lifetime: Arc::new(Lifetime {
                    raw,
                    _adapter: adapter,
                    queue: Mutex::new(()),
                }),
            })
        }
    }

    pub(super) fn lifetime(&self) -> Arc<Lifetime> {
        Arc::clone(&self.lifetime)
    }

    pub(super) fn queue_lock(&self) -> Result<MutexGuard<'_, ()>, String> {
        self.lifetime.try_queue_lock()
    }

    pub fn validate_image(&self, format: u32, extent: Extent3D) -> Result<(), String> {
        let info = PhysicalDeviceImageFormatInfo2 {
            s_type: 1_000_059_004,
            p_next: null(),
            format,
            type_: image_type(extent),
            tiling: 0,
            usage: 7,
            flags: 0,
        };
        let mut properties = ImageFormatProperties2 {
            s_type: 1_000_059_003,
            p_next: null_mut(),
            ..unsafe { zeroed() }
        };
        check(
            unsafe {
                vkGetPhysicalDeviceImageFormatProperties2(
                    self.adapter.physical,
                    &info,
                    &mut properties,
                )
            },
            "query texture format limits; use the Software renderer if unavailable",
        )?;
        let limit = properties.max_extent;
        let within = |size: u32, max: u32| size > 0 && size <= max;
        if !within(extent.width, limit.width)
            || !within(extent.height, limit.height)
            || !within(extent.depth, limit.depth.max(1))
            || properties.sample_counts & 1 == 0
        {
            return Err(format!(
                "renderer.limit: Vulkan texture {}×{}×{} exceeds the format's device limit {}×{}×{}; use the Software renderer",
                extent.width, extent.height, extent.depth, limit.width, limit.height, limit.depth,
            ));
        }
        Ok(())
    }

    pub fn allocate(&self, req: MemoryRequirements, flags: u32) -> Result<Handle, String> {
        self.allocate_chained(req, flags, null())
    }

    pub fn allocate_chained(
        &self,
        req: MemoryRequirements,
        flags: u32,
        chain: *const c_void,
    ) -> Result<Handle, String> {
        let index = (0..self.memory.memory_type_count)
            .find(|&i| {
                req.memory_type_bits & (1 << i) != 0
                    && self.memory.memory_types[i as usize].property_flags & flags == flags
            })
            .ok_or("renderer.unavailable: No compatible Vulkan memory type")?;
        let info = MemoryAllocateInfo {
            s_type: 5,
            p_next: chain,
            allocation_size: req.size,
            memory_type_index: index,
        };
        let mut memory = 0;
        check(
            unsafe { vkAllocateMemory(self.raw, &info, null(), &mut memory) },
            "allocate",
        )?;
        Ok(memory)
    }
}

impl Drop for Lifetime {
    fn drop(&mut self) {
        unsafe { vkDestroyDevice(self.raw, null()) };
    }
}
