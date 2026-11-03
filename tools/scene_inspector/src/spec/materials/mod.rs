//  MATERIALS.rs
//    by Lut99
//
//  Description:
//!   Provides rasterization things for materials in the raytracer.
//

// Modules


/***** LIBRARY *****/
/// Marks something as being a rasterizable material.
pub trait Material {
    /// The static [`wgpu::ShaderModuleDescriptor`] for this type.
    const SHADER_MODULE_DESCRIPTOR: wgpu::ShaderModuleDescriptor<'static>;

    /// Creates a new [`wgpu::FragmentState`] for this object's fragment shader.
    ///
    /// # Arguments
    /// - `shader`: An already compiled [`ShaderModule`] to put in the fragment state.
    fn fragment_state(shader: &wgpu::ShaderModule) -> wgpu::FragmentState<'_>;

    /// Returns all of the additional bind groups for this material's shaders.
    fn bind_group_layouts() -> impl Iterator<Item = &'static wgpu::BindGroupLayout>;
}
