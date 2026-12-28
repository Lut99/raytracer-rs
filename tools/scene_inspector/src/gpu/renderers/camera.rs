//  CAMERA RENDERER.rs
//    by Lut99
//
//  Description:
//!   Implements a one-off pipeline for showing the camera's viewbox in the
//!   world.
//

use wgpu::util::DeviceExt as _;

use super::super::pipeline::Pipeline;
use crate::math::Camera;


/***** LIBRARY *****/
pub struct CameraRenderer {
    indices:  wgpu::Buffer,
    pipeline: Pipeline,
}

// Constructor
impl CameraRenderer {
    pub fn new(device: &wgpu::Device, surface_format: wgpu::TextureFormat, cam_bind_group_layout: &wgpu::BindGroupLayout) -> Self {
        // Prepare the index buffer
        let indices = (0..18).collect::<Vec<u16>>();
        let indices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label:    Some("camera renderer index buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage:    wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
        });



        // Prepare the shaders
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label:  Some(&format!("camera renderer shader module")),
            source: wgpu::ShaderSource::Wgsl(include_str!("./camera.wgsl").into()),
        });
        let vstate = wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[],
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

        // Build the pipeline, and, therefor, self
        Self { indices, pipeline: Pipeline::new("camera renderer", device, &[Some(cam_bind_group_layout)], vstate, fstate, pstate) }
    }
}

// GPU
impl CameraRenderer {
    /// Records the draw call of the camera renderer on the pipeline.
    pub fn record_on(&self, cam: &Camera, pass: &mut wgpu::RenderPass<'_>) {
        self.pipeline.record_on(pass);
        pass.set_bind_group(0, cam.bind_group(), &[]);
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
        pass.draw_indexed(0..18, 0, 0..1);
    }
}
