//  OBJECT.rs
//    by Lut99
//
//  Description:
//!   Defines a single, renderable object.
//

use std::collections::HashMap;

use crate::gpu::vertex_list::VertexList;
use crate::spec::transforms::Transforms;


/***** LIBRARY *****/
/// Defines a single, renderable object.
pub struct Object {
    // Properties

    // Mesh
    /// The list of vertices with diffuse material for this object.
    ///
    /// Every entry corresponds to an entry in the diffuse material list.
    pub vs_diffuse: HashMap<usize, VertexList>,

    // Transforms
    /// All of the transforms.
    pub transforms: Transforms,
}

// Constructors
impl Object {
    /// Creates a new, empty object.
    #[inline(always)]
    pub fn new() -> Self { Self { vs_diffuse: HashMap::new(), transforms: Transforms::new() } }

    /// Creates a new, empty object but with space for some materials.
    ///
    /// # Arguments
    /// - `capacity`: The number of new material entries to reserve space for. Might be more than
    ///   requested, see [`Vec::with_capacity()`].
    #[inline(always)]
    pub fn with_capacity(capacity: usize) -> Self { Self { vs_diffuse: HashMap::with_capacity(capacity), transforms: Transforms::new() } }
}

// GPU
impl Object {
    /// Loads the vertex buffer's resources, internally.
    pub fn load_gpu(&mut self, device: &wgpu::Device, trans_bind_group_layout: &wgpu::BindGroupLayout) {
        for (i, vs) in self.vs_diffuse.values_mut().enumerate() {
            vs.load_gpu(&format!("diffuse vertex buffer {i}"), device);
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
    pub fn record_on(&self, offset: u32, mat_i: usize, pass: &mut wgpu::RenderPass<'_>) -> u32 {
        let Some(vs) = self.vs_diffuse.get(&mat_i) else { panic!("Unknown material index {mat_i}") };

        // Attach the transform matrix
        self.transforms.record_on(offset, pass);
        // Attach the vertices & indices
        vs.record_on(pass);

        // Return how many were attached
        vs.len()
    }
}
