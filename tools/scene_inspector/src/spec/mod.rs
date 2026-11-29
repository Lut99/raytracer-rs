//  SPEC.rs
//    by Lut99
//
//  Description:
//!   Defines the rasterization compatability layer on top of objects,
//!   materials, etc defined in [`raytracer::specifications`].
//

// Modules
// pub mod materials;
// pub mod objects;
pub mod triangle_diffuse;

// Imports
use crate::gpu::Pipeline;


/***** INTERFACES *****/
/// Defines a renderer for a specific object/material combination.
pub trait Renderer {
    /// Returns a Pipeline with loaded GPU resources to render the objects in this renderer.
    ///
    /// Use [`Renderer::update()`] when you made changes to the object list to only change the
    /// updated parts instead of producing a whole new pipeline.
    ///
    /// # Arguments
    /// - `device`: A [`wgpu::Device`] for creating GPU resources on.
    /// - `surface_format`: A [`wgpu::TextureFormat`] describing what format the target surface
    ///   has.
    /// - `cam_bind_group_layout`: A [`wgpu::BindGroupLayout`] created by the camera so it may be
    ///   attached in your pipeline.
    ///
    /// # Returns
    /// A new [`Pipeline`], ready for rendering.
    fn create_pipeline(&self, device: &wgpu::Device, surface_format: wgpu::TextureFormat, cam_bind_group_layout: &wgpu::BindGroupLayout) -> Pipeline;

    /// Updates a Pipeline with new/changed objects.
    ///
    /// # Arguments
    /// - `device`: A [`wgpu::Device`] for (re-)creating GPU resources on.
    /// - `surface_format`: A [`wgpu::TextureFormat`] describing what format the target surface
    ///   has.
    /// - `cam_bind_group_layout`: A [`wgpu::BindGroupLayout`] created by the camera so it may be
    ///   attached in your pipeline.
    /// - `pipeline`: A [`Pipeline`] **created with this Renderer.**
    fn update_pipeline(
        &self,
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
        cam_bind_group_layout: &wgpu::BindGroupLayout,
        pipeline: &mut Pipeline,
    ) {
        /* Default impl: very dumb */
        *pipeline = self.create_pipeline(device, surface_format, cam_bind_group_layout);
    }
}
