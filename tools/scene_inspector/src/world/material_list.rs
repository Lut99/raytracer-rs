//  MATERIAL LIST.rs
//    by Lut99
//
//  Description:
//!   Defines a list of instances of a specific material type.
//

use std::fmt::Debug;

use log::debug;

use crate::gpu::renderers::VertexRenderer;
use crate::gpu::renderers::vertex::DrawRecord;
use crate::spec::materials::{LoadedMaterial, Material};


/***** LIBRARY *****/
/// A list of materials together with their renderer.
pub struct MaterialList<M> {
    /// The list of instantiated materials.
    mats:     Vec<M>,
    /// The list of loaded materials, as GPU resources.
    ///
    /// When loaded, this list is precisely as long as `mats`.
    loaded:   Vec<LoadedMaterial>,
    /// The renderer use to render.
    renderer: Option<VertexRenderer<M>>,
}

// Constructors
impl<M> MaterialList<M> {
    /// Constructor for the MaterialList that intializes it as empty.
    #[inline(always)]
    pub const fn new() -> Self { Self { mats: Vec::new(), loaded: Vec::new(), renderer: None } }
}

// Collection
impl<M: Debug> MaterialList<M> {
    /// Inserts a new material.
    ///
    /// # Arguments
    /// - `mat`: The `M`aterial to push.
    ///
    /// # Returns
    /// The index of that material.
    #[inline]
    pub fn push(&mut self, mat: M) -> usize {
        let pos = self.mats.len();
        debug!(target: "World::from_scene_file", "Inserterting {mat:?} at {pos}");
        self.mats.push(mat);
        pos
    }
}
impl<M: Debug + PartialEq> MaterialList<M> {
    /// Inserts the given material in the list if it didn't exist, or else returns its index.
    ///
    /// # Arguments
    /// - `mat`: The `M`aterial to push.
    ///
    /// # Returns
    /// The index of that material.
    #[inline]
    pub fn find_or_insert(&mut self, mat: M) -> usize {
        for (i, m) in self.mats.iter().enumerate() {
            if &mat == m {
                return i;
            }
        }
        self.push(mat)
    }
}
impl<M> MaterialList<M> {
    /// Gives immutable access to a specific material.
    #[inline(always)]
    pub fn get(&self, mat_i: usize) -> Option<&M> { self.mats.get(mat_i) }



    /// The current number of materials.
    #[inline(always)]
    pub const fn len(&self) -> usize { self.mats.len() }
}

// GPU
impl<M: Material> MaterialList<M> {
    /// Loads this MaterialList's GPU resources.
    pub fn load_gpu(
        &mut self,
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
        cam_bind_group_layout: &wgpu::BindGroupLayout,
        light_bind_group_layout: &wgpu::BindGroupLayout,
        trans_bind_group_layout: &wgpu::BindGroupLayout,
    ) {
        let renderer = VertexRenderer::<M>::new(device, surface_format, cam_bind_group_layout, light_bind_group_layout, trans_bind_group_layout);
        self.loaded.clear();
        self.loaded.reserve(self.mats.len());
        for mat in &self.mats {
            self.loaded.push(mat.load_gpu(device, renderer.mat_bind_group_layout()));
        }
        self.renderer = Some(renderer);
    }

    /// Records this material list's resources on the pipeline.
    #[track_caller]
    pub fn record_on(&self, offset: u32, pass: &mut wgpu::RenderPass<'_>, mut func: impl for<'b, 'c> FnMut(usize, DrawRecord<'b, 'c>)) {
        let Some(renderer) = &self.renderer else { panic!("Call MaterialList::load_gpu() before calling MaterialList::record_on()") };

        // Start recording each material
        let mut rec = renderer.start_record_on(pass);
        for (i, loaded_mat) in self.loaded.iter().enumerate() {
            let rec = rec.record_mat(offset, loaded_mat);
            func(i, rec);
        }
    }
}
