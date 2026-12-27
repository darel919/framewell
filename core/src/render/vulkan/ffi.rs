pub use super::types::*;
use std::ffi::c_void;

#[link(name = "vulkan")]
unsafe extern "C" {
    pub fn vkCreateInstance(
        p_create_info: *const InstanceCreateInfo,
        p_allocator: *const c_void,
        p_instance: *mut Handle,
    ) -> i32;
    pub fn vkDestroyInstance(instance: Handle, p_allocator: *const c_void);
    pub fn vkEnumerateInstanceExtensionProperties(
        p_layer_name: *const i8,
        p_property_count: *mut u32,
        p_properties: *mut Extension,
    ) -> i32;
    pub fn vkEnumeratePhysicalDevices(
        instance: Handle,
        p_physical_device_count: *mut u32,
        p_physical_devices: *mut Handle,
    ) -> i32;
    pub fn vkGetPhysicalDeviceProperties(physical_device: Handle, p_properties: *mut Properties);
    pub fn vkGetPhysicalDeviceQueueFamilyProperties(
        physical_device: Handle,
        p_queue_family_property_count: *mut u32,
        p_queue_family_properties: *mut QueueFamilyProperties,
    );
    pub fn vkGetPhysicalDeviceMemoryProperties(
        physical_device: Handle,
        p_memory_properties: *mut PhysicalDeviceMemoryProperties,
    );
    pub fn vkGetPhysicalDeviceProperties2(
        physical_device: Handle,
        properties: *mut PhysicalDeviceProperties2,
    );
    pub fn vkGetPhysicalDeviceFormatProperties(
        physical_device: Handle,
        format: u32,
        properties: *mut FormatProperties,
    );
    pub fn vkGetPhysicalDeviceImageFormatProperties2(
        physical_device: Handle,
        info: *const PhysicalDeviceImageFormatInfo2,
        properties: *mut ImageFormatProperties2,
    ) -> i32;
    pub fn vkCreateFence(
        device: Handle,
        info: *const FenceCreateInfo,
        allocator: *const c_void,
        fence: *mut Handle,
    ) -> i32;
    pub fn vkWaitForFences(
        device: Handle,
        count: u32,
        fences: *const Handle,
        wait_all: u32,
        timeout_ns: u64,
    ) -> i32;
    pub fn vkDestroyFence(device: Handle, fence: Handle, allocator: *const c_void);
    pub fn vkCreateDevice(
        physical_device: Handle,
        p_create_info: *const DeviceCreateInfo,
        p_allocator: *const c_void,
        p_device: *mut Handle,
    ) -> i32;
    pub fn vkDestroyDevice(device: Handle, p_allocator: *const c_void);
    pub fn vkGetDeviceQueue(
        device: Handle,
        queue_family_index: u32,
        queue_index: u32,
        p_queue: *mut Handle,
    );
    pub fn vkGetDeviceProcAddr(device: Handle, p_name: *const i8) -> *const c_void;
    pub fn vkEnumerateDeviceExtensionProperties(
        physical_device: Handle,
        p_layer_name: *const i8,
        p_property_count: *mut u32,
        p_properties: *mut Extension,
    ) -> i32;
    pub fn vkGetPhysicalDeviceFeatures2(
        physical_device: Handle,
        p_features: *mut PhysicalDeviceFeatures2,
    );
    pub fn vkCreateSamplerYcbcrConversion(
        device: Handle,
        p_create_info: *const SamplerYcbcrConversionCreateInfo,
        p_allocator: *const c_void,
        p_ycbcr_conversion: *mut Handle,
    ) -> i32;
    pub fn vkDestroySamplerYcbcrConversion(
        device: Handle,
        ycbcr_conversion: Handle,
        p_allocator: *const c_void,
    );
    pub fn vkCreateBuffer(
        device: Handle,
        p_create_info: *const BufferCreateInfo,
        p_allocator: *const c_void,
        p_buffer: *mut Handle,
    ) -> i32;
    pub fn vkDestroyBuffer(device: Handle, buffer: Handle, p_allocator: *const c_void);
    pub fn vkCreateImage(
        device: Handle,
        p_create_info: *const ImageCreateInfo,
        p_allocator: *const c_void,
        p_image: *mut Handle,
    ) -> i32;
    pub fn vkDestroyImage(device: Handle, image: Handle, p_allocator: *const c_void);
    pub fn vkGetBufferMemoryRequirements(
        device: Handle,
        buffer: Handle,
        p_memory_requirements: *mut MemoryRequirements,
    );
    pub fn vkGetImageMemoryRequirements(
        device: Handle,
        image: Handle,
        p_memory_requirements: *mut MemoryRequirements,
    );
    pub fn vkAllocateMemory(
        device: Handle,
        p_allocate_info: *const MemoryAllocateInfo,
        p_allocator: *const c_void,
        p_memory: *mut Handle,
    ) -> i32;
    pub fn vkFreeMemory(device: Handle, memory: Handle, p_allocator: *const c_void);
    pub fn vkBindBufferMemory(
        device: Handle,
        buffer: Handle,
        memory: Handle,
        memory_offset: u64,
    ) -> i32;
    pub fn vkBindImageMemory(
        device: Handle,
        image: Handle,
        memory: Handle,
        memory_offset: u64,
    ) -> i32;
    pub fn vkMapMemory(
        device: Handle,
        memory: Handle,
        offset: u64,
        size: u64,
        flags: u32,
        pp_data: *mut *mut c_void,
    ) -> i32;
    pub fn vkUnmapMemory(device: Handle, memory: Handle);
    pub fn vkCreateImageView(
        device: Handle,
        p_create_info: *const ImageViewCreateInfo,
        p_allocator: *const c_void,
        p_view: *mut Handle,
    ) -> i32;
    pub fn vkDestroyImageView(device: Handle, image_view: Handle, p_allocator: *const c_void);
    pub fn vkCreateSampler(
        device: Handle,
        p_create_info: *const SamplerCreateInfo,
        p_allocator: *const c_void,
        p_sampler: *mut Handle,
    ) -> i32;
    pub fn vkDestroySampler(device: Handle, sampler: Handle, p_allocator: *const c_void);
    pub fn vkCreateShaderModule(
        device: Handle,
        p_create_info: *const ShaderModuleCreateInfo,
        p_allocator: *const c_void,
        p_shader_module: *mut Handle,
    ) -> i32;
    pub fn vkDestroyShaderModule(device: Handle, shader_module: Handle, p_allocator: *const c_void);
    pub fn vkCreateComputePipelines(
        device: Handle,
        pipeline_cache: Handle,
        create_info_count: u32,
        p_create_infos: *const ComputePipelineCreateInfo,
        p_allocator: *const c_void,
        p_pipelines: *mut Handle,
    ) -> i32;
    pub fn vkDestroyPipeline(device: Handle, pipeline: Handle, p_allocator: *const c_void);
    pub fn vkCreateDescriptorSetLayout(
        device: Handle,
        p_create_info: *const DescriptorSetLayoutCreateInfo,
        p_allocator: *const c_void,
        p_set_layout: *mut Handle,
    ) -> i32;
    pub fn vkDestroyDescriptorSetLayout(
        device: Handle,
        descriptor_set_layout: Handle,
        p_allocator: *const c_void,
    );
    pub fn vkCreatePipelineLayout(
        device: Handle,
        p_create_info: *const PipelineLayoutCreateInfo,
        p_allocator: *const c_void,
        p_pipeline_layout: *mut Handle,
    ) -> i32;
    pub fn vkDestroyPipelineLayout(
        device: Handle,
        pipeline_layout: Handle,
        p_allocator: *const c_void,
    );
    pub fn vkCreateDescriptorPool(
        device: Handle,
        p_create_info: *const DescriptorPoolCreateInfo,
        p_allocator: *const c_void,
        p_descriptor_pool: *mut Handle,
    ) -> i32;
    pub fn vkDestroyDescriptorPool(
        device: Handle,
        descriptor_pool: Handle,
        p_allocator: *const c_void,
    );
    pub fn vkResetDescriptorPool(device: Handle, descriptor_pool: Handle, flags: u32) -> i32;
    pub fn vkAllocateDescriptorSets(
        device: Handle,
        p_allocate_info: *const DescriptorSetAllocateInfo,
        p_descriptor_sets: *mut Handle,
    ) -> i32;
    pub fn vkUpdateDescriptorSets(
        device: Handle,
        descriptor_write_count: u32,
        p_descriptor_writes: *const WriteDescriptorSet,
        descriptor_copy_count: u32,
        p_descriptor_copies: *const u32,
    );
    pub fn vkCreateCommandPool(
        device: Handle,
        p_create_info: *const CommandPoolCreateInfo,
        p_allocator: *const c_void,
        p_command_pool: *mut Handle,
    ) -> i32;
    pub fn vkDestroyCommandPool(device: Handle, command_pool: Handle, p_allocator: *const c_void);
    pub fn vkResetCommandPool(device: Handle, command_pool: Handle, flags: u32) -> i32;
    pub fn vkAllocateCommandBuffers(
        device: Handle,
        p_allocate_info: *const CommandBufferAllocateInfo,
        p_command_buffers: *mut Handle,
    ) -> i32;
    pub fn vkBeginCommandBuffer(
        command_buffer: Handle,
        p_begin_info: *const CommandBufferBeginInfo,
    ) -> i32;
    pub fn vkEndCommandBuffer(command_buffer: Handle) -> i32;
    pub fn vkCmdBindPipeline(command_buffer: Handle, pipeline_bind_point: u32, pipeline: Handle);
    pub fn vkCmdBindDescriptorSets(
        command_buffer: Handle,
        pipeline_bind_point: u32,
        layout: Handle,
        first_set: u32,
        descriptor_set_count: u32,
        p_descriptor_sets: *const Handle,
        dynamic_offset_count: u32,
        p_dynamic_offsets: *const u32,
    );
    pub fn vkCmdDispatch(
        command_buffer: Handle,
        group_count_x: u32,
        group_count_y: u32,
        group_count_z: u32,
    );
    pub fn vkCmdPipelineBarrier(
        command_buffer: Handle,
        src_stage_mask: u32,
        dst_stage_mask: u32,
        dependency_flags: u32,
        memory_barrier_count: u32,
        p_memory_barriers: *const MemoryBarrier,
        buffer_memory_barrier_count: u32,
        p_buffer_memory_barriers: *const u32,
        image_memory_barrier_count: u32,
        p_image_memory_barriers: *const ImageMemoryBarrier,
    );
    pub fn vkCmdCopyBuffer(
        command_buffer: Handle,
        src_buffer: Handle,
        dst_buffer: Handle,
        region_count: u32,
        p_regions: *const BufferCopy,
    );
    pub fn vkCmdCopyBufferToImage(
        command_buffer: Handle,
        src_buffer: Handle,
        dst_image: Handle,
        dst_image_layout: u32,
        region_count: u32,
        p_regions: *const BufferImageCopy,
    );
    pub fn vkCmdCopyImageToBuffer(
        command_buffer: Handle,
        src_image: Handle,
        src_image_layout: u32,
        dst_buffer: Handle,
        region_count: u32,
        p_regions: *const BufferImageCopy,
    );
    pub fn vkCmdFillBuffer(
        command_buffer: Handle,
        dst_buffer: Handle,
        dst_offset: u64,
        size: u64,
        data: u32,
    );
    pub fn vkQueueSubmit(
        queue: Handle,
        submit_count: u32,
        p_submits: *const SubmitInfo,
        fence: Handle,
    ) -> i32;
    pub fn vkQueueWaitIdle(queue: Handle) -> i32;
    pub fn vkCreateQueryPool(
        device: Handle,
        p_create_info: *const QueryPoolCreateInfo,
        p_allocator: *const c_void,
        p_query_pool: *mut Handle,
    ) -> i32;
    pub fn vkDestroyQueryPool(device: Handle, query_pool: Handle, p_allocator: *const c_void);
    pub fn vkGetQueryPoolResults(
        device: Handle,
        query_pool: Handle,
        first_query: u32,
        query_count: u32,
        data_size: usize,
        p_data: *mut c_void,
        stride: u64,
        flags: u32,
    ) -> i32;
    pub fn vkCmdResetQueryPool(
        command_buffer: Handle,
        query_pool: Handle,
        first_query: u32,
        query_count: u32,
    );
    pub fn vkCmdWriteTimestamp(
        command_buffer: Handle,
        pipeline_stage: u32,
        query_pool: Handle,
        query: u32,
    );
}

#[repr(C)]
pub struct BufferCopy {
    pub src_offset: u64,
    pub dst_offset: u64,
    pub size: u64,
}
