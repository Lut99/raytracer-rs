//  LIGHTS LIST.rs
//    by Lut99
//
//  Description:
//!   Defines a list of all lights in a scene.
//

use log::info;
use wgpu::util::DeviceExt;

use super::material_list::MaterialList;
use super::object::Object;
use crate::spec::materials::DiffuseLight;


/***** LIBRARY *****/
/// All lights in the scene.
pub struct LightList {
    /// All of the lights' positions (4D array) and colors (4D array).
    lights: Vec<[[f32; 4]; 2]>,
    /// The GPU buffer of the above.
    gpu:    Option<wgpu::BindGroup>,
}

// Constructors
impl LightList {
    #[inline(always)]
    pub const fn new() -> Self { Self { lights: Vec::new(), gpu: None } }

    /// Loads the light list from an already loaded list of objects.
    pub fn from_objs<'o>(ambient: DiffuseLight, diffuse_light: &MaterialList<DiffuseLight>, objs: impl IntoIterator<Item = &'o Object>) -> Self {
        // Go thru all of the objects with lights
        // NOTE: We always inject the first light as a strub, representing the ambient lighting
        let mut lights = vec![[[0.0, 0.0, 0.0, 1.0], ambient.color]];
        for obj in objs {
            for (mat_i, vs) in &obj.vs_diffuse_light {
                // Compute the average position in all of this
                let avg = vs.compute_average_point();

                // Resolve the color
                let color = diffuse_light.get(*mat_i).unwrap().color;

                // Put them in a single matrix and return
                lights.push([[avg[0], avg[1], avg[2], 1.0], color]);
            }
        }
        Self { lights, gpu: None }
    }
}

// GPU
impl LightList {
    pub const BIND_GROUP_LAYOUT_DESCRIPTOR: wgpu::BindGroupLayoutDescriptor<'static> = wgpu::BindGroupLayoutDescriptor {
        label:   Some("lights bind group layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    };

    pub fn load_gpu(&mut self, device: &wgpu::Device, light_bind_group_layout: &wgpu::BindGroupLayout) {
        info!("{} light(s) in LightList", self.lights.len());

        // Load the lights into a buffer
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label:    Some("lights buffer"),
            contents: bytemuck::cast_slice(&self.lights),
            usage:    wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        });

        // Create a bind group with it
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label:   Some("lights bind group"),
            layout:  light_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding:  0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &buffer, offset: 0, size: None }),
            }],
        });

        // Store that
        self.gpu = Some(bind_group);
    }

    #[inline]
    pub const fn bind_group(&self) -> Option<&wgpu::BindGroup> { self.gpu.as_ref() }
}
