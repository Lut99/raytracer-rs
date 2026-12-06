//  MATERIAL.rs
//    by Lut99
//
//  Description:
//!   Defines all supported materials by the rasterizer and how to draw them.
//

// Modules
mod diffuse;
mod diffuse_light;
mod simple;

// Exports
pub use diffuse::Diffuse;
pub use diffuse_light::DiffuseLight;
pub use simple::StaticColor;


/***** INTERFACE *****/
/// Defines how to draw a material.
pub trait Material: PartialEq {
    /* Setup */
    /// Declares how many and which resources to attach to a pipeline for this material.
    const BIND_GROUP_LAYOUT_DESCRIPTOR: Option<wgpu::BindGroupLayoutDescriptor<'static>>;

    /// Declares where and how to load the shader code for this material.
    const SHADER_MODULE_DESCRIPTOR: wgpu::ShaderModuleDescriptor<'static>;

    /// Declares the name of the shader entrypoint.
    const SHADER_ENTRYPOINT: &'static str;


    /* GPU */
    /// Loads any internal GPU resources before rendering.
    ///
    /// # Arguments
    /// - `device`: A [`wgpu::Device`] to create resource on, if applicable.
    /// - `layout`: A [`wgpu::BindGroupLayout`] created using
    ///   [`Material::BIND_GROUP_LAYOUT_DESCRIPTOR`] (if there was any).
    fn load_gpu(&self, device: &wgpu::Device, layout: Option<&wgpu::BindGroupLayout>) -> LoadedMaterial;
}





/***** LIBRARY *****/
/// Describes a material that is loaded and ready to rumble.
#[derive(Debug)]
pub struct LoadedMaterial {
    /// The list of bind groups to attach at render time.
    pub bind_groups: Vec<wgpu::BindGroup>,
}

// GPU
impl LoadedMaterial {
    /// Writes any resources used by this material to the given [`wgpu::RenderPass`].
    ///
    /// You can assume [`Material::load_gpu()`] is called before this is called.
    ///
    /// # Arguments
    /// - `offset`: The offset for bind group indices for this material.
    pub fn record_on(&self, offset: u32, pass: &mut wgpu::RenderPass<'_>) {
        for (i, bind_group) in self.bind_groups.iter().enumerate() {
            pass.set_bind_group(offset + i as u32, bind_group, &[]);
        }
    }
}
