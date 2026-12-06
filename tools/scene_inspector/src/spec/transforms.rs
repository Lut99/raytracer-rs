//  TRANSFORMS.rs
//    by Lut99
//
//  Description:
//!   All of the transformations in one struct, one matrix.
//

use log::warn;
use raytracer::specifications::transforms as rtt;
use wgpu::util::DeviceExt;

use crate::math::{Deg, Mat4, Vec3};


/***** AUXILLARY *****/
/// Describes what the transform is.
#[derive(Clone, Copy, Debug)]
pub enum Transform {
    /// Rotational transform around the X-axis.
    RotateX(Deg),
    /// Rotational transform around the Y-axis.
    RotateY(Deg),
    /// Rotational transform around the Z-axis.
    RotateZ(Deg),
    /// Positional transform.
    Translate(Vec3),
}

// Transform
impl Transform {
    /// Turns this Transform into a matrix.
    #[inline(always)]
    pub fn as_mat4(self) -> Mat4 {
        match self {
            Self::RotateX(angle) => Mat4::x_rotation(angle),
            Self::RotateY(angle) => Mat4::y_rotation(angle),
            Self::RotateZ(angle) => Mat4::z_rotation(angle),
            Self::Translate(pos) => Mat4::translation(pos),
        }
    }
}





/***** LIBRARY *****/
#[derive(Debug)]
pub struct Transforms {
    /// All the transforms applied to an object.
    transforms: Vec<Transform>,
    /// GPU
    gpu: Option<wgpu::BindGroup>,
}

// Constructors
impl Transforms {
    /// Constructor for the Transforms that initializes it as empty.
    #[inline(always)]
    pub const fn new() -> Self { Self { transforms: Vec::new(), gpu: None } }

    /// Constructor for the Transforms that initializes it as empty but with a given capacity.
    #[inline(always)]
    pub fn with_capacity(capacity: usize) -> Self { Self { transforms: Vec::with_capacity(capacity), gpu: None } }

    /// Loads the transforms from a list of [`raytracer`] transforms.
    #[inline(always)]
    pub fn from_transforms(trans: impl IntoIterator<Item = rtt::Transform>) -> Self {
        let trans = trans.into_iter();
        let size_hint = trans.size_hint();
        let mut transforms = Vec::with_capacity(size_hint.1.unwrap_or(size_hint.0));
        for trans in trans {
            match trans {
                rtt::Transform::RotateX(t) => transforms.push(Transform::RotateX(t.angle)),
                rtt::Transform::RotateY(t) => transforms.push(Transform::RotateY(t.angle)),
                rtt::Transform::RotateZ(t) => transforms.push(Transform::RotateZ(t.angle)),
                rtt::Transform::Translate(t) => transforms.push(Transform::Translate(t.pos)),
                trans => warn!("Encountered unsupported transform {trans:?}"),
            }
        }
        Self { transforms, gpu: None }
    }
}

// GPU
impl Transforms {
    /// The descriptor for this transform's bind group layout.
    pub const BIND_GROUP_LAYOUT_DESCRIPTOR: wgpu::BindGroupLayoutDescriptor<'static> = wgpu::BindGroupLayoutDescriptor {
        label:   Some("transformation bind group layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        }],
    };

    /// Loads all transforms as a single transformation matrix on the GPU.
    pub fn load_gpu(&mut self, device: &wgpu::Device, trans_bind_group_layout: &wgpu::BindGroupLayout) {
        // Build a single matrix representing the transformation
        let mut mat = Mat4::identity();
        for trans in &self.transforms {
            mat = mat.matmul(trans.as_mat4());
        }

        // Put it in a buffer on the GPU
        // NOTE: We do a transpose because that's what WGPU expects
        let mat = mat.transpose().as_f32();
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label:    Some("transformation buffer"),
            contents: bytemuck::cast_slice(&mat),
            usage:    wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label:   Some("transformation bind group"),
            layout:  trans_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding:  0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &buffer, offset: 0, size: None }),
            }],
        });

        // Store the resources
        self.gpu = Some(bind_group);
    }

    /// Records the internal bind group to a given render pass
    pub fn record_on(&self, offset: u32, pass: &mut wgpu::RenderPass<'_>) {
        let Some(bind_group) = &self.gpu else { panic!("Call Transforms::load_gpu() before calling Transforms::record_on()") };
        pass.set_bind_group(offset, bind_group, &[]);
    }
}





#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Vec4;

    #[test]
    fn test_transforms() {
        let transforms = Transforms::from_transforms([rtt::Transform::Translate(rtt::Translate { pos: Vec3::new(-1.0, -1.0, -1.0) })]);

        // Build a single matrix representing the transformation
        let mut mat = Mat4::identity();
        for trans in &transforms.transforms {
            mat = mat.matmul(trans.as_mat4());
        }

        assert_eq!(mat.vecmul(Vec4::new(0.0, 0.0, 0.0, 1.0)), Vec4::new(-1.0, -1.0, -1.0, 1.0));
    }
}
