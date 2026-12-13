//  OBJECTS RENDERER.rs
//    by Lut99
//
//  Description:
//!   A renderer for objects.
//

// Modules
mod material;

// Imports & Exports
use material::MaterialRenderer;

use crate::math::Camera;
use crate::spec::materials::{Diffuse, DiffuseLight};
use crate::spec::transforms::Transforms;
use crate::world::{LightList, World};


/***** LIBRARY *****/
/// A renderer for all materials, not just a specific one.
pub struct ObjectsRenderer {
    // Loose resources
    /// Bind group layouts for the lights list.
    light_bind_group_layout: wgpu::BindGroupLayout,
    /// Bind group layouts for the transformations matrix.
    trans_bind_group_layout: wgpu::BindGroupLayout,

    // Nested renderers
    /// The renderer for diffuse materials.
    pub diffuse: MaterialRenderer<Diffuse>,
    /// The renderer for diffuse lights.
    pub diffuse_light: MaterialRenderer<DiffuseLight>,
}

// Constructors
impl ObjectsRenderer {
    /// Constructor for the ObjectsRenderer that initializes it from the material lists given.
    ///
    /// # Arguments
    /// - `device`: A [`wgpu::Device`] for creating GPU resources on.
    /// - `surface_format`: A [`wgpu::TextureFormat`] describing what format the target surface
    ///   has.
    /// - `cam_bind_group_layout`: A [`wgpu::BindGroupLayout`] created by the camera so it may be
    ///   attached in your pipeline.
    #[inline]
    pub fn new(device: &wgpu::Device, surface_format: wgpu::TextureFormat, cam_bind_group_layout: &wgpu::BindGroupLayout) -> Self {
        // Build bind group layouts we'll need
        let light_bind_group_layout = device.create_bind_group_layout(&LightList::BIND_GROUP_LAYOUT_DESCRIPTOR);
        let trans_bind_group_layout = device.create_bind_group_layout(&Transforms::BIND_GROUP_LAYOUT_DESCRIPTOR);

        // Build self
        Self {
            diffuse: MaterialRenderer::new(device, surface_format, cam_bind_group_layout, &light_bind_group_layout, &trans_bind_group_layout),
            diffuse_light: MaterialRenderer::new(device, surface_format, cam_bind_group_layout, &light_bind_group_layout, &trans_bind_group_layout),
            light_bind_group_layout,
            trans_bind_group_layout,
        }
    }
}

// GPU
impl ObjectsRenderer {
    /// Writes all pipelines' draw calls to a render pass.
    ///
    /// # Arguments
    /// - `cam`: A [`Camera`] to render with.
    /// - `world`: The [`World`] to render.
    /// - `pass`: The [`wgpu::RenderPass`] to write to.
    pub fn record_on(&self, cam: &Camera, world: &World, pass: &mut wgpu::RenderPass<'_>) {
        // Set the camera & lights always at the start
        pass.set_bind_group(0, cam.bind_group(), &[]);
        pass.set_bind_group(1, world.lights.bind_group(), &[]);

        // Start recording each material
        let mut rec = self.diffuse.start_record_on(pass);
        for (i, mat) in world.diffuse.iter_loaded().enumerate() {
            let mut rec = rec.record_mat(2, mat);
            for obj in &world.objs {
                rec.record_diffuse_on(obj, i);
            }
        }
        let mut rec = self.diffuse_light.start_record_on(pass);
        for (i, mat) in world.diffuse_light.iter_loaded().enumerate() {
            let mut rec = rec.record_mat(2, mat);
            for obj in &world.objs {
                rec.record_diffuse_light_on(obj, i);
            }
        }
    }



    /// Provides access to the bind group layout of the light list.
    pub const fn light_bind_group_layout(&self) -> &wgpu::BindGroupLayout { &self.light_bind_group_layout }

    /// Provides access to the bind group layout of the transforms matrix.
    pub const fn trans_bind_group_layout(&self) -> &wgpu::BindGroupLayout { &self.trans_bind_group_layout }
}
