//  DIFFUSE LIGHT.rs
//    by Lut99
//
//  Description:
//!   A basic lighting object.
//

use std::borrow::Cow;
use std::num::NonZeroU64;

use raytracer::specifications::{materials as rtm, scene as rts};
use wgpu::util::DeviceExt as _;

use super::{LoadedMaterial, Material};


/***** LIBRARY *****/
/// Defines a material that emits light in all directions.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct DiffuseLight {
    /// The color of the diffuse.
    pub color: [f32; 4],
}

// Interfaces
impl Material for DiffuseLight {
    const BIND_GROUP_LAYOUT_DESCRIPTOR: Option<wgpu::BindGroupLayoutDescriptor<'static>> = Some(wgpu::BindGroupLayoutDescriptor {
        label:   Some("diffuse light bind group layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: Some(NonZeroU64::new(std::mem::size_of::<[f32; 4]>() as u64).unwrap()),
            },
            count: None,
        }],
    });

    const SHADER_MODULE_DESCRIPTOR: wgpu::ShaderModuleDescriptor<'static> = wgpu::ShaderModuleDescriptor {
        label:  Some("diffuse light shader module"),
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(include_str!("./diffuse_light.wgsl"))),
    };

    const SHADER_ENTRYPOINT: &'static str = "fs_main";


    fn load_gpu(&self, device: &wgpu::Device, layout: Option<&wgpu::BindGroupLayout>) -> LoadedMaterial {
        // Load the color into a buffer
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label:    Some("diffuse light color buffer"),
            contents: bytemuck::cast_slice(&self.color),
            usage:    wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        // Create a bind group out of it
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label:   Some("diffuse light bind group"),
            layout:  layout.unwrap(),
            entries: &[wgpu::BindGroupEntry {
                binding:  0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &buffer, offset: 0, size: None }),
            }],
        });

        // OK, done
        LoadedMaterial { bind_groups: vec![bind_group] }
    }
}

// Conversion
impl From<rtm::DiffuseLight> for DiffuseLight {
    #[inline(always)]
    fn from(value: rtm::DiffuseLight) -> Self {
        Self { color: [value.color.r.min(1.0) as f32, value.color.g.min(1.0) as f32, value.color.b.min(1.0) as f32, value.color.a.min(1.0) as f32] }
    }
}
impl From<rts::Background> for DiffuseLight {
    #[inline]
    fn from(value: rts::Background) -> Self {
        match value {
            rts::Background::Color(c) => Self { color: [c.r.min(1.0) as f32, c.g.min(1.0) as f32, c.b.min(1.0) as f32, c.a.min(1.0) as f32] },
            rts::Background::IlluminatedSky => Self { color: [0.5, 0.7, 1.0, 1.0] },
            rts::Background::None => Self { color: [0.0, 0.0, 0.0, 1.0] },
        }
    }
}
