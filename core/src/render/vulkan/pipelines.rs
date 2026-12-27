use super::device::check;
use super::ffi::*;
use crate::render::gles::android::uniforms::Uniforms;
use crate::render::gles::shaders::{ALL, Shader};
use std::cell::Cell;
use std::ffi::CStr;
use std::mem::zeroed;
use std::ptr::null;

const BINDINGS: [u32; 5] = [7, 7, 7, 6, 1];

fn kernel(shader: Shader, surface: bool) -> (&'static [u8], &'static [&'static str]) {
    include!(concat!(env!("OUT_DIR"), "/kernels.rs"))
}

pub struct Values {
    names: &'static [&'static str],
    words: Cell<[u32; 64]>,
}

impl Values {
    pub fn new(shader: Shader, size: (usize, usize)) -> Self {
        Self::for_input(shader, size, false)
    }

    pub fn for_input(shader: Shader, size: (usize, usize), surface: bool) -> Self {
        let values = Self {
            names: kernel(shader, surface).1,
            words: Cell::new([0; 64]),
        };
        values.pair(c"resolution", [size.0 as f32, size.1 as f32]);
        values
    }

    pub fn words(&self) -> [u32; 64] {
        self.words.get()
    }

    fn write(&self, name: &CStr, data: &[u32]) {
        if let Some(index) = self
            .names
            .iter()
            .position(|n| n.as_bytes() == name.to_bytes())
        {
            let mut words = self.words.get();
            words[index * 4..][..data.len()].copy_from_slice(data);
            self.words.set(words);
        }
    }
}

impl Uniforms for Values {
    fn integer(&self, name: &CStr, value: i32) {
        self.write(name, &[value as u32]);
    }

    fn scalar(&self, name: &CStr, value: f32) {
        self.write(name, &[value.to_bits()]);
    }

    fn pair(&self, name: &CStr, value: [f32; 2]) {
        self.write(name, &value.map(f32::to_bits));
    }

    fn triple(&self, name: &CStr, value: [f32; 3]) {
        self.write(name, &value.map(f32::to_bits));
    }

    fn quad(&self, name: &CStr, value: [f32; 4]) {
        self.write(name, &value.map(f32::to_bits));
    }

    fn offsets(&self, values: [f32; 9]) {
        let mut padded = [0; 12];
        for (i, v) in values.iter().enumerate() {
            padded[i / 3 * 4 + i % 3] = v.to_bits();
        }
        self.write(c"offsets", &padded);
    }
}

pub struct Pipelines {
    device: Handle,
    pub layout: Handle,
    pub descriptors: Handle,
    sampler: Handle,
    pub stages: [Handle; ALL.len()],
}

impl Pipelines {
    pub fn create(device: Handle) -> Result<Self, String> {
        let mut programs = Self {
            device,
            layout: 0,
            descriptors: 0,
            sampler: 0,
            stages: [0; ALL.len()],
        };
        programs.layouts(null())?;
        unsafe {
            let sampler = SamplerCreateInfo {
                s_type: 31,
                ..zeroed()
            };
            check(
                vkCreateSampler(device, &sampler, null(), &mut programs.sampler),
                "sampler",
            )?;
        }
        for shader in ALL {
            programs.stages[shader as usize] = programs.compile(shader, false)?;
        }
        Ok(programs)
    }

    pub fn for_surface(device: Handle, sampler: &Handle) -> Result<Self, String> {
        let mut programs = Self {
            device,
            layout: 0,
            descriptors: 0,
            sampler: 0,
            stages: [0; ALL.len()],
        };
        programs.layouts(sampler)?;
        for shader in [Shader::Fit, Shader::Geometry] {
            programs.stages[shader as usize] = programs.compile(shader, true)?;
        }
        Ok(programs)
    }

    fn layouts(&mut self, immutable: *const Handle) -> Result<(), String> {
        let bindings = [0, 1, 2, 3, 4].map(|binding| DescriptorSetLayoutBinding {
            binding,
            descriptor_type: BINDINGS[binding as usize],
            descriptor_count: 1,
            stage_flags: 32,
            p_immutable_samplers: if binding == 4 { immutable } else { null() },
        });
        unsafe {
            let sets = DescriptorSetLayoutCreateInfo {
                s_type: 32,
                binding_count: bindings.len() as u32,
                p_bindings: bindings.as_ptr(),
                ..zeroed()
            };
            check(
                vkCreateDescriptorSetLayout(self.device, &sets, null(), &mut self.descriptors),
                "bindings",
            )?;
            let layout = PipelineLayoutCreateInfo {
                s_type: 30,
                set_layout_count: 1,
                p_set_layouts: &self.descriptors,
                ..zeroed()
            };
            check(
                vkCreatePipelineLayout(self.device, &layout, null(), &mut self.layout),
                "layout",
            )
        }
    }

    fn compile(&self, shader: Shader, surface: bool) -> Result<Handle, String> {
        let code = kernel(shader, surface).0;
        let words: Vec<_> = code
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        let mut module = 0;
        let mut pipeline = 0;
        unsafe {
            let info = ShaderModuleCreateInfo {
                s_type: 16,
                code_size: code.len(),
                p_code: words.as_ptr(),
                ..zeroed()
            };
            check(
                vkCreateShaderModule(self.device, &info, null(), &mut module),
                "shader",
            )?;
            let stage = PipelineShaderStageCreateInfo {
                s_type: 18,
                stage: 32,
                module,
                p_name: c"main".as_ptr().cast(),
                ..zeroed()
            };
            let compute = ComputePipelineCreateInfo {
                s_type: 29,
                stage,
                layout: self.layout,
                ..zeroed()
            };
            let result =
                vkCreateComputePipelines(self.device, 0, 1, &compute, null(), &mut pipeline);
            vkDestroyShaderModule(self.device, module, null());
            check(result, &format!("{shader:?} pipeline"))?;
        }
        Ok(pipeline)
    }

    pub fn update(&self, set: Handle, buffers: &[DescriptorBufferInfo; 4], view: Handle) {
        let image = DescriptorImageInfo {
            sampler: self.sampler,
            image_view: view,
            image_layout: 5,
        };
        let writes = [0, 1, 2, 3, 4].map(|i| WriteDescriptorSet {
            s_type: 35,
            dst_set: set,
            dst_binding: i as u32,
            descriptor_type: BINDINGS[i],
            descriptor_count: 1,
            p_buffer_info: buffers.get(i).map_or(null(), std::ptr::from_ref),
            p_image_info: &image,
            ..unsafe { zeroed() }
        });
        unsafe { vkUpdateDescriptorSets(self.device, 5, writes.as_ptr(), 0, null()) };
    }
}

impl Drop for Pipelines {
    fn drop(&mut self) {
        unsafe {
            for &stage in &self.stages {
                vkDestroyPipeline(self.device, stage, null());
            }
            vkDestroySampler(self.device, self.sampler, null());
            vkDestroyPipelineLayout(self.device, self.layout, null());
            vkDestroyDescriptorSetLayout(self.device, self.descriptors, null());
        }
    }
}
