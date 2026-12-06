//  OBJECT.rs
//    by Lut99
//
//  Description:
//!   Defines a single, renderable object.
//

use std::collections::HashMap;

use super::vertex_list::VertexList;
use crate::spec::transforms::Transforms;


/***** LIBRARY *****/
/// Defines a single, renderable object.
#[derive(Debug)]
pub struct Object {
    // Properties

    // Mesh
    /// The list of vertices with diffuse material for this object.
    ///
    /// Every entry corresponds to an entry in the diffuse material list.
    pub vs_diffuse: HashMap<usize, VertexList>,
    /// The list of vertices with diffuse lighting material for this object.
    ///
    /// Every entry corresponds to an entry in the diffuse material list.
    pub vs_diffuse_light: HashMap<usize, VertexList>,

    // Transforms
    /// All of the transforms.
    pub transforms: Transforms,
}

// Constructors
impl Object {
    /// Creates a new, empty object.
    #[inline(always)]
    pub fn new() -> Self { Self { vs_diffuse: HashMap::new(), vs_diffuse_light: HashMap::new(), transforms: Transforms::new() } }
}

// GPU
impl Object {
    /// Loads the vertex buffer's resources, internally.
    pub fn load_gpu(&mut self, device: &wgpu::Device, trans_bind_group_layout: &wgpu::BindGroupLayout) {
        for (i, vs) in self.vs_diffuse.values_mut().enumerate() {
            vs.load_gpu(&format!("diffuse vertex buffer {i}"), device);
        }
        for (i, vs) in self.vs_diffuse_light.values_mut().enumerate() {
            vs.load_gpu(&format!("diffuse light vertex buffer {i}"), device);
        }
        self.transforms.load_gpu(device, trans_bind_group_layout);
    }

    /// Records this object's resources on the given pass.
    ///
    /// # Arguments
    /// - `offset`: The bind group offset for the  transform matrix.
    /// - `mat_i`: The index of the material which we're rendering.
    ///
    /// # Returns
    /// The number of vertices (as index count) attached.
    #[track_caller]
    pub fn record_diffuse_on(&self, offset: u32, mat_i: usize, pass: &mut wgpu::RenderPass<'_>) -> u32 {
        let Some(vs) = self.vs_diffuse.get(&mat_i) else { return 0 };

        // Attach the transform matrix
        self.transforms.record_on(offset, pass);
        // Attach the vertices & indices
        vs.record_on(pass);

        // Return how many were attached
        vs.len()
    }

    /// Records this object's resources on the given pass.
    ///
    /// # Arguments
    /// - `offset`: The bind group offset for the  transform matrix.
    /// - `mat_i`: The index of the material which we're rendering.
    ///
    /// # Returns
    /// The number of vertices (as index count) attached.
    #[track_caller]
    pub fn record_diffuse_light_on(&self, offset: u32, mat_i: usize, pass: &mut wgpu::RenderPass<'_>) -> u32 {
        let Some(vs) = self.vs_diffuse_light.get(&mat_i) else { return 0 };

        // Attach the transform matrix
        self.transforms.record_on(offset, pass);
        // Attach the vertices & indices
        vs.record_on(pass);

        // Return how many were attached
        vs.len()
    }
}
