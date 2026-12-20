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
    /// The pipeline which this is all about.
    pipeline: wgpu::RenderPipeline,
}

// Constructors
impl Pipeline {
    /// Constructor for a Pipeline.
    ///
    /// This version uses [`Depth::depth_stencil_state()`] as the depth stencil state.
    ///
    /// # Arguments
    /// - `label`: A debug help for this pipeline to recognize it later.
    /// - `device`: A [`wgpu::Device`] for creating GPU resources on.
    /// - `bind_group_layouts`: Any [`wgpu::BindGroupLayout`]s to attach to the pipeline.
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
        bind_group_layouts: &[Option<&wgpu::BindGroupLayout>],
        vshader: wgpu::VertexState<'_>,
        fshader: Option<wgpu::FragmentState<'_>>,
        pstate: wgpu::PrimitiveState,
    ) -> Self {
        Self::with_dstate(label, device, bind_group_layouts, vshader, fshader, pstate, Some(Depth::depth_stencil_state()))
    }

    /// Constructor for a Pipeline that renders using a custom [`wgpu::DepthStencilState`].
    ///
    /// # Arguments
    /// - `label`: A debug help for this pipeline to recognize it later.
    /// - `device`: A [`wgpu::Device`] for creating GPU resources on.
    /// - `bind_group_layouts`: Any [`wgpu::BindGroupLayout`]s to attach to the pipeline.
    /// - `vshader`: A [`wgpu::VertexState`] describing how to deal with the input vertices.
    /// - `fshader`: a [`wgpu::FragmentState`] describing how to deal with coloring the input
    ///   vertices.
    /// - `pstate`: A [`wgpu::PrimitiveState`] describing how to interpret the list of vertices.
    /// - `dstate`: A [`wgpu::DepthStencilState`] describing how to utilize the depth buffer.
    ///
    /// # Returns
    /// A new Pipeline.
    #[track_caller]
    pub fn with_dstate(
        label: &'static str,
        device: &wgpu::Device,
        bind_group_layouts: &[Option<&wgpu::BindGroupLayout>],
        vshader: wgpu::VertexState<'_>,
        fshader: Option<wgpu::FragmentState<'_>>,
        pstate: wgpu::PrimitiveState,
        dstate: Option<wgpu::DepthStencilState>,
    ) -> Self {
        // Prepare loading the pipeline
        debug!(target: "Pipeline::new", "Preparing for render pipeline creation...");
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(&format!("{label} pipeline layout")),
            bind_group_layouts,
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
            depth_stencil: dstate,
            multisample: wgpu::MultisampleState { count: 1, mask: !0, alpha_to_coverage_enabled: false },
            multiview_mask: None,
            cache: None,
        });

        // Done, create self
        Self { pipeline }
    }
}

// Pipeline
impl Pipeline {
    /// Records this pipeline on the given render pass.
    #[inline(always)]
    pub fn record_on(&self, pass: &mut wgpu::RenderPass<'_>) { pass.set_pipeline(&self.pipeline); }
}
