//  OBJECTS.rs
//    by Lut99
//
//  Description:
//!   Provides rasterization things for objects in the raytracer.
//

// Modules
pub mod triangle;


/***** LIBRARY *****/
/// Marks something as being a rasterizable object with some `M`aterial.
pub trait ObjectRenderer<M> {
    /// The type of every element that is being rendered.
    type Elem;

    //     /// The static [`wgpu::ShaderModuleDescriptor`] for this type.
    //     const SHADER_MODULE_DESCRIPTOR: wgpu::ShaderModuleDescriptor<'static>;
    //
    //     /// The state [`wgpu::PrimitiveState`] for this type.
    //     const PRIMITIVE_STATE: wgpu::PrimitiveState;
    //
    //
    //     /// Creates a new [`wgpu::VertexState`] for this object's vertex shader.
    //     ///
    //     /// # Arguments
    //     /// - `shader`: An already compiled [`ShaderModule`] to put in the vertex state.
    //     fn vertex_state(shader: &wgpu::ShaderModule) -> wgpu::VertexState<'_>;
    //
    //     /// Returns all of the additional bind groups for this object's shaders.
    //     fn bind_group_layouts() -> impl Iterator<Item = &'static wgpu::BindGroupLayout>;
    //
    //
    //     /// Records this object's rendering thingys on the given render pass.
    //     ///
    //     /// # Arguments
    //     /// - `bind_index`: The index of the last bound bind group. Keep updated for the next shader.
    //     /// - `pass`: The [`wgpu::RenderPass`] to record on.
    //     fn record_on(&self, bind_index: &mut u32, pass: &mut wgpu::RenderPass);
}
