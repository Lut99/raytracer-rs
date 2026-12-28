//  DIFFUSE.rs
//    by Lut99
//
//  Description:
//!   Contributes [`Diffuse`].
//

use std::borrow::Cow;
use std::num::NonZeroU64;

use raytracer::specifications::materials as rtm;
use wgpu::util::DeviceExt as _;

use super::{LoadedMaterial, Material};


/***** LIBRARY *****/
/// Defines a material that scatters randomly.
///
/// Note this aggregates multiple materials from the raytracer.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Diffuse {
    /// The color of the diffuse.
    pub color: [f32; 4],
}

// Interfaces
impl Material for Diffuse {
    const BIND_GROUP_LAYOUT_DESCRIPTOR: Option<wgpu::BindGroupLayoutDescriptor<'static>> = Some(wgpu::BindGroupLayoutDescriptor {
        label:   Some("diffuse bind group layout"),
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
        label:  Some("diffuse shader module"),
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(include_str!("./diffuse.wgsl"))),
    };

    const SHADER_ENTRYPOINT: &'static str = "fs_main";


    fn load_gpu(&self, device: &wgpu::Device, layout: Option<&wgpu::BindGroupLayout>) -> LoadedMaterial {
        // Load the color into a buffer
        println!("Diffuse {:?}", self.color);
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label:    Some("diffuse color buffer"),
            contents: bytemuck::cast_slice(&self.color),
            usage:    wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        // Create a bind group out of it
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label:   Some("diffuse bind group"),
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
impl From<rtm::Diffuse> for Diffuse {
    #[inline(always)]
    fn from(value: rtm::Diffuse) -> Self { Self { color: [value.color.r as f32, value.color.g as f32, value.color.b as f32, value.color.a as f32] } }
}
impl From<rtm::Lambertian> for Diffuse {
    #[inline(always)]
    fn from(value: rtm::Lambertian) -> Self {
        Self { color: [value.color.r as f32, value.color.g as f32, value.color.b as f32, value.color.a as f32] }
    }
}
