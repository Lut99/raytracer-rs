//  PIPELINE.rs
//    by Lut99
//
//  Description:
//!   Defines a render pipeline that renders one specific object and material
//!   pair.
//

use log::debug;

use super::Depth;


/***** LIBRARY *****/
/// Defines a single "GPU codeblock" that renders a single object/material combination.
pub struct Pipeline {
    /// The material's resources layout.
    mat_bind_group_layout: Option<wgpu::BindGroupLayout>,
    /// The pipeline which this is all about.
    pipeline: wgpu::RenderPipeline,
}

// Constructors
impl Pipeline {
    /// Constructor for a Pipeline.
    ///
    /// # Arguments
    /// - `label`: A debug help for this pipeline to recognize it later.
    /// - `device`: A [`wgpu::Device`] for creating GPU resources on.
    /// - `cam_bind_group_layout`: The [`wgpu::BindGroupLayout`] for the camera.
    /// - `mat_bind_group_layout`: The [`wgpu::BindGroupLayout`] for the material.
    /// - `vshader`: A [`wgpu::VertexState`] describing how to deal with the input vertices.
    /// - `fshader`: a [`wgpu::FragmentState`] describing how to deal with coloring the input
    ///   vertices.
    /// - `pstate`: A [`wgpu::PrimitiveState`] describing how to interpret the list of vertices.
    ///
    /// # Returns
    /// A new Pipeline.
    #[track_caller]
    pub fn new(
        label: &'static str,
        device: &wgpu::Device,
        cam_bind_group_layout: &wgpu::BindGroupLayout,
        light_bind_group_layout: Option<&wgpu::BindGroupLayout>,
        trans_bind_group_layout: Option<&wgpu::BindGroupLayout>,
        mat_bind_group_layout: Option<wgpu::BindGroupLayout>,
        vshader: wgpu::VertexState<'_>,
        fshader: Option<wgpu::FragmentState<'_>>,
        pstate: wgpu::PrimitiveState,
    ) -> Self {
        // Prepare loading the pipeline
        debug!(target: "Pipeline::new", "Preparing for render pipeline creation...");
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(&format!("{label} pipeline layout")),
            bind_group_layouts: &[Some(cam_bind_group_layout), light_bind_group_layout, trans_bind_group_layout, mat_bind_group_layout.as_ref()],
            immediate_size: 0,
        });

        // Create the pipeline
        debug!(target: "Pipeline::new", "Creating render pipeline...");
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(&format!("{label} pipeline")),
            layout: Some(&pipeline_layout),
            vertex: vshader,
            fragment: fshader,
            primitive: pstate,
            depth_stencil: Some(Depth::depth_stencil_state()),
            multisample: wgpu::MultisampleState { count: 1, mask: !0, alpha_to_coverage_enabled: false },
            multiview_mask: None,
            cache: None,
        });

        // Done, create self
        Self { mat_bind_group_layout, pipeline }
    }
}

// Pipeline
impl Pipeline {
    /// Returns the bind group layout for the material.
    #[inline(always)]
    pub const fn mat_bind_group_layout(&self) -> Option<&wgpu::BindGroupLayout> { self.mat_bind_group_layout.as_ref() }



    /// Records this pipeline on the given render pass.
    #[inline(always)]
    pub fn record_on(&self, pass: &mut wgpu::RenderPass<'_>) { pass.set_pipeline(&self.pipeline); }
}
