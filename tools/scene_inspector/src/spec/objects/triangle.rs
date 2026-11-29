//  TRIANGLE.rs
//    by Lut99
//
//  Description:
//!   Implements [`Object`] for raytracer's [`Triangle`].
//

use std::borrow::Cow;

use raytracer::specifications::objects::Triangle;

use super::ObjectRenderer;


/***** AUXILLARY *****/
/// Defines a single vertex.
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    position:   [f32; 3],
    tex_coords: [f32; 2],
}

// Vertex
impl Vertex {
    /// Returns the [`VertexBufferLayout`] required to read this.
    #[inline]
    pub const fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode:    wgpu::VertexStepMode::Vertex,
            attributes:   &[wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32x3 }, wgpu::VertexAttribute {
                offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                shader_location: 1,
                format: wgpu::VertexFormat::Float32x2,
            }],
        }
    }
}





/***** IMPLS *****/
/// Renders triangles on pipelines.
pub struct TriangleRenderer;

// Interface
impl<M> ObjectRenderer<M> for TriangleRenderer {
    type Elem = Triangle<M>;

    //     const SHADER_MODULE_DESCRIPTOR: wgpu::ShaderModuleDescriptor<'static> = wgpu::ShaderModuleDescriptor {
    //         label:  Some("triangle shader module"),
    //         source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(include_str!("./triangle.wgsl"))),
    //     };
    //
    //     const PRIMITIVE_STATE: wgpu::PrimitiveState = wgpu::PrimitiveState {
    //         topology: wgpu::PrimitiveTopology::TriangleList,
    //         strip_index_format: None,
    //         front_face: wgpu::FrontFace::Ccw,
    //         cull_mode: Some(wgpu::Face::Back),
    //         polygon_mode: wgpu::PolygonMode::Fill,
    //         unclipped_depth: false,
    //         conservative: false,
    //     };
    //
    //     #[inline]
    //     fn vertex_state(shader: &wgpu::ShaderModule) -> wgpu::VertexState<'_> {
    //         const VERTEX_STATE_BUFFERS: &'static [Option<wgpu::VertexBufferLayout<'static>>; 1] = &[Some(Vertex::desc())];
    //         wgpu::VertexState {
    //             module: shader,
    //             entry_point: Some("vs_main"),
    //             buffers: VERTEX_STATE_BUFFERS,
    //             compilation_options: wgpu::PipelineCompilationOptions::default(),
    //         }
    //     }
    //
    //     #[inline]
    //     fn bind_group_layouts() -> impl Iterator<Item = &'static wgpu::BindGroupLayout> { [].into_iter() }
    //
    //     #[inline]
    //     fn record_on(&self, bind_index: &mut u32, pass: &mut wgpu::RenderPass) {}
}
