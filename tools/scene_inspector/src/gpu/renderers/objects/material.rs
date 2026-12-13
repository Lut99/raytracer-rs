//  MATERIAL RENDERER.rs
//    by Lut99
//
//  Description:
//!   A renderer for drawing triangles with one specific (instantiated!)
//!   material.
//

use std::marker::PhantomData;

use super::super::super::pipeline::Pipeline;
use super::super::super::vertex::Vertex;
use crate::spec::materials::{LoadedMaterial, Material};
use crate::world::object::Object;


/***** LIBRARY *****/
/// A renderer for vertices with a specific but generic material `M`.
pub struct MaterialRenderer<M> {
    _mat: PhantomData<M>,
    mat_bind_group_layout: Option<wgpu::BindGroupLayout>,
    pipeline: Pipeline,
}

// Constructors
impl<M: Material> MaterialRenderer<M> {
    /// Creates a new MaterialRenderer.
    ///
    /// # Arguments
    /// - `device`: A [`wgpu::Device`] for creating GPU resources on.
    /// - `surface_format`: A [`wgpu::TextureFormat`] describing what format the target surface
    ///   has.
    /// - `cam_bind_group_layout`: A [`wgpu::BindGroupLayout`] created by the camera so it may be
    ///   attached in your pipeline.
    /// - `light_bind_group_layout`: A [`wgpu::BindGroupLayout`] created by the lights list.
    /// - `trans_bind_group_layout`: A [`wgpu::BindGroupLayout`] created by the transition matrix
    ///   so it may be attached in your pipeline.
    pub fn new(
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
        cam_bind_group_layout: &wgpu::BindGroupLayout,
        light_bind_group_layout: &wgpu::BindGroupLayout,
        trans_bind_group_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        // Define the bind group layouts for this renderer
        let mat_bind_group_layout = M::BIND_GROUP_LAYOUT_DESCRIPTOR.as_ref().map(|bgld| device.create_bind_group_layout(bgld));

        // Prepare the shaders
        // Vertex
        let vshader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label:  Some(&format!("triangle diffuse renderer shader module")),
            source: wgpu::ShaderSource::Wgsl(include_str!("./objects.wgsl").into()),
        });
        let vstate = wgpu::VertexState {
            module: &vshader,
            entry_point: Some("vs_main"),
            buffers: &[Some(Vertex::desc())],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        };

        // Fragment
        let fshader = device.create_shader_module(M::SHADER_MODULE_DESCRIPTOR);
        let fstate = Some(wgpu::FragmentState {
            module: &fshader,
            entry_point: Some(M::SHADER_ENTRYPOINT),
            targets: &[Some(wgpu::ColorTargetState {
                format:     surface_format,
                blend:      Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        });

        // Define the primitive state
        let pstate = wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: Some(wgpu::Face::Back),
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        };

        // Build the pipeline and, therefor, self
        Self {
            _mat: PhantomData,
            pipeline: Pipeline::new(
                "triangle diffuse renderer",
                device,
                &[Some(cam_bind_group_layout), Some(light_bind_group_layout), Some(trans_bind_group_layout), mat_bind_group_layout.as_ref()],
                vstate,
                fstate,
                pstate,
            ),
            mat_bind_group_layout,
        }
    }
}

// Access
impl<M> MaterialRenderer<M> {
    /// Returns the bind group layout for the material.
    #[inline(always)]
    pub const fn mat_bind_group_layout(&self) -> Option<&wgpu::BindGroupLayout> { self.mat_bind_group_layout.as_ref() }
}

// GPU
impl<M> MaterialRenderer<M> {
    /// Writes this Pipeline's global part to the given render pass.
    ///
    /// Call the resulting [`PipelineRecord::record_draw()`] to give it objects and data to render.
    ///
    /// # Arguments
    /// - `pass`: The [`wgpu::RenderPass`] to render on.
    pub fn start_record_on<'p, 'e>(&self, pass: &'p mut wgpu::RenderPass<'e>) -> MatRecord<'p, 'e> {
        // Prepare the pipeline
        self.pipeline.record_on(pass);

        // Continue recording
        MatRecord(pass)
    }
}



/// Allows one to inject material properties in the render pass.
pub struct MatRecord<'p, 'e>(&'p mut wgpu::RenderPass<'e>);

// GPU
impl<'p, 'e> MatRecord<'p, 'e> {
    /// Writes a draw call to the internal render pass using the given data.
    ///
    /// # Arguments
    /// - `offset`: The offset of bind groups for all those that came before.
    /// - `mat`: A [`Material`] containing the vertices to draw.
    #[track_caller]
    pub fn record_mat(&mut self, offset: u32, mat: &LoadedMaterial) -> DrawRecord<'_, 'e> {
        // Attach the material resources
        mat.record_on(offset + 1, self.0);

        // Continue recording
        DrawRecord(offset, self.0)
    }
}



/// Allows one to do the last recording step which includes a draw call.
pub struct DrawRecord<'p, 'e>(u32, &'p mut wgpu::RenderPass<'e>);

// GPU
impl<'p, 'e> DrawRecord<'p, 'e> {
    /// Writes a draw call to the internal render pass using the given data.
    ///
    /// # Arguments
    /// - `obj`: An [`Object`] containing the vertices to draw.
    /// - `mat_i`: The index of the material we're rendering.
    #[track_caller]
    pub fn record_diffuse_on(&mut self, obj: &Object, mat_i: usize) {
        // Attach the transformation matrix
        let vs_count = obj.record_diffuse_on(self.0, mat_i, self.1);

        // Run the draw call! (If there was anything to draw)
        if vs_count > 0 {
            self.1.draw_indexed(0..vs_count, 0, 0..1);
        }
    }

    /// Writes a draw call to the internal render pass using the given data.
    ///
    /// # Arguments
    /// - `obj`: An [`Object`] containing the vertices to draw.
    /// - `mat_i`: The index of the material we're rendering.
    #[track_caller]
    pub fn record_diffuse_light_on(&mut self, obj: &Object, mat_i: usize) {
        // Attach the transformation matrix
        let vs_count = obj.record_diffuse_light_on(self.0, mat_i, self.1);

        // Run the draw call! (If there was anything to draw)
        if vs_count > 0 {
            self.1.draw_indexed(0..vs_count, 0, 0..1);
        }
    }
}
