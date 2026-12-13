//  AXES.rs
//    by Lut99
//
//  Description:
//!   Renders axis on the screen.
//

use wgpu::util::DeviceExt as _;

use super::super::pipeline::Pipeline;
use crate::math::Camera;


/***** CONSTANTS *****/
const VERTICES: [AxisVertex; 6] = [
    AxisVertex { pos: -f32::MAX, axis: 0 },
    AxisVertex { pos: f32::MAX, axis: 0 },
    AxisVertex { pos: -f32::MAX, axis: 1 },
    AxisVertex { pos: f32::MAX, axis: 1 },
    AxisVertex { pos: -f32::MAX, axis: 2 },
    AxisVertex { pos: f32::MAX, axis: 2 },
];





/***** AUXILLARY *****/
/// Axis vertex.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct AxisVertex {
    /// The position of the vertex.
    pos:  f32,
    /// The axis of the vertex.
    axis: u32,
}

impl AxisVertex {
    /// Returns the [`wgpu::VertexBufferLayout`] required to read this.
    #[inline]
    pub const fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<AxisVertex>() as wgpu::BufferAddress,
            step_mode:    wgpu::VertexStepMode::Vertex,
            attributes:   &[wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32 }, wgpu::VertexAttribute {
                offset: std::mem::size_of::<f32>() as wgpu::BufferAddress,
                shader_location: 1,
                format: wgpu::VertexFormat::Uint32,
            }],
        }
    }
}





/***** LIBRARY *****/
pub struct AxesRenderer {
    vertices: wgpu::Buffer,
    pipeline: Pipeline,
}

// Constructor
impl AxesRenderer {
    pub fn new(device: &wgpu::Device, surface_format: wgpu::TextureFormat, cam_bind_group_layout: &wgpu::BindGroupLayout) -> Self {
        // Prepare the shaders
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label:  Some(&format!("axes renderer shader module")),
            source: wgpu::ShaderSource::Wgsl(include_str!("./axes.wgsl").into()),
        });
        let vstate = wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(AxisVertex::desc())],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        };
        let fstate = Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format:     surface_format,
                blend:      Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        });

        // Define the primitive state
        let pstate = wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::LineList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        };

        // Initialize the vertex buffer
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label:    Some("axis vertex buffer"),
            contents: bytemuck::cast_slice(&VERTICES),
            usage:    wgpu::BufferUsages::VERTEX,
        });

        // Build the pipeline, and, therefor, self
        Self { vertices, pipeline: Pipeline::new("axes renderer", device, &[Some(cam_bind_group_layout)], vstate, fstate, pstate) }
    }
}

// GPU
impl AxesRenderer {
    /// Records the draw call of the axis renderer on the pipeline.
    pub fn record_on(&self, cam: &Camera, pass: &mut wgpu::RenderPass<'_>) {
        self.pipeline.record_on(pass);
        pass.set_bind_group(0, cam.bind_group(), &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..VERTICES.len() as u32, 0..1);
    }
}
