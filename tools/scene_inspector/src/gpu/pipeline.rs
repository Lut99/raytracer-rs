//  PIPELINE.rs
//    by Lut99
//
//  Description:
//!   Defines a render pipeline that renders one specific object and material
//!   pair.
//

use log::debug;
use wgpu::util::DeviceExt;

use super::Depth;
use crate::math::Camera;

//
// /***** CONSTANTS *****/
// const VERTICES: &[Vertex] = &[
//     Vertex { position: [-0.0868241, 0.49240386, 0.0], tex_coords: [0.4131759, 0.00759614] }, // A
//     Vertex { position: [-0.49513406, 0.06958647, 0.0], tex_coords: [0.0048659444, 0.43041354] }, // B
//     Vertex { position: [-0.21918549, -0.44939706, 0.0], tex_coords: [0.28081453, 0.949397] }, // C
//     Vertex { position: [0.35966998, -0.3473291, 0.0], tex_coords: [0.85967, 0.84732914] },   // D
//     Vertex { position: [0.44147372, 0.2347359, 0.0], tex_coords: [0.9414737, 0.2652641] },   // E
// ];
//
// const INDICES: &[u16] = &[0, 1, 4, 1, 2, 4, 2, 3, 4];





/***** HELPERS *****/
enum BindGroupOrReference {
    BindGroup(wgpu::BindGroup),
    Camera,
}





/***** AUXILLARY *****/
/// Describes the layout of the vertex buffer.
#[derive(Clone, Copy, Debug)]
pub struct VertexBufferDescriptor {
    /// A label for debugging this descriptor.
    pub label: &'static str,
    /// The number of vertices in the buffer.
    pub len:   u32,
}

/// Describes the vertex buffer.
#[derive(Clone, Copy, Debug)]
pub struct VertexBufferAttachment<'a> {
    pub desc: VertexBufferDescriptor,
    pub data: &'a [u8],
}



/// Describes the layout of a new buffer to attach to a [`Pipeline`].
#[derive(Clone, Copy, Debug)]
pub struct BufferDescriptor {
    // Plain data
    /// A label for debugging this descriptor.
    pub label:  &'static str,
    /// Describes how the buffer will be used.
    pub usages: wgpu::BufferUsages,
    /// The number of elements in the buffer.
    pub len:    u32,
}



/// Describes a new buffer to attach to a [`Pipeline`].
#[derive(Clone, Copy, Debug)]
pub enum BufferAttachment<'a> {
    /// Creates a new buffer just for this pipeline.
    New { desc: BufferDescriptor, data: &'a [u8] },
    /// References the external camera buffer.
    Camera,
}





/***** LIBRARY *****/
/// Defines a single "GPU codeblock" that renders a single object/material combination.
pub struct Pipeline {
    /// The descriptor of the vertex buffer attached to this pipeline.
    vbuffer:  (VertexBufferDescriptor, wgpu::Buffer),
    /// The list of buffers attached to this Pipeline. Note this excludes the vertex buffer!
    buffers:  Vec<BindGroupOrReference>,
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
    /// - `bind_group_layouts`: A list of [`wgpu::BindGroupLayout`]s to initialize the bind group
    ///   layouts for this pipeline.
    /// - `vshader`: A [`wgpu::VertexState`] describing how to deal with the input vertices.
    /// - `fshader`: a [`wgpu::FragmentState`] describing how to deal with coloring the input
    ///   vertices.
    /// - `pstate`: A [`wgpu::PrimitiveState`] describing how to interpret the list of vertices.
    /// - `vbuffer`: A [`VertexBufferAttachment`] describing how to attach the vertex buffer.
    /// - `buffers`: A list of [`BufferAttachment`]s describing which buffers to attach to the
    ///   pipeline and which contents they have.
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
        vbuffer: VertexBufferAttachment<'_>,
        buffers: &[BufferAttachment<'_>],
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
            depth_stencil: Some(Depth::depth_stencil_state()),
            multisample: wgpu::MultisampleState { count: 1, mask: !0, alpha_to_coverage_enabled: false },
            multiview_mask: None,
            cache: None,
        });

        // Load the vertex buffer
        let vbuffer = (
            vbuffer.desc,
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label:    Some(vbuffer.desc.label),
                contents: vbuffer.data,
                usage:    wgpu::BufferUsages::VERTEX,
            }),
        );

        // Load all the buffers, figuring out special ones as we go
        let mut bufs = Vec::with_capacity(buffers.len() - 1);
        for (buf, layout) in buffers.into_iter().zip(bind_group_layouts) {
            match buf {
                BufferAttachment::New { desc, data } => {
                    // Load the data
                    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label:    Some(desc.label),
                        contents: data,
                        usage:    desc.usages,
                    });

                    // Create a bind group for this buffer and add that instead
                    bufs.push(BindGroupOrReference::BindGroup(device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label:   Some(&format!("{} bind group", desc.label)),
                        layout:  layout.unwrap(),
                        entries: &[wgpu::BindGroupEntry {
                            binding:  0,
                            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &buffer, offset: 0, size: None }),
                        }],
                    })));
                },

                BufferAttachment::Camera => bufs.push(BindGroupOrReference::Camera),
            }
        }

        // Done, create self
        Self { vbuffer, buffers: bufs, pipeline }
    }
}

// GPU
impl Pipeline {
    /// Writes this pipeline's draw call to a render pass.
    ///
    /// # Arguments
    /// - `cam`: The current [`Camera`] to pass to pipelines.
    /// - `pass`: The [`wgpu::RenderPass`] to write to.
    pub fn record_on(&self, cam: &Camera, pass: &mut wgpu::RenderPass) {
        // Write the structs
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.vbuffer.1.slice(..));
        for (i, bind_group) in self.buffers.iter().enumerate() {
            match bind_group {
                BindGroupOrReference::BindGroup(bg) => pass.set_bind_group(i as u32, bg, &[]),
                BindGroupOrReference::Camera => pass.set_bind_group(i as u32, cam.bind_group(), &[]),
            }
        }
        pass.draw(0..self.vbuffer.0.len, 0..1);

        // pass.set_bind_group(0, self.tex.bind_group(), &[]);
        // pass.set_index_buffer(self.ibuffer.buffer_slice(..), wgpu::IndexFormat::Uint16);
        // pass.draw_indexed(0..self.ibuffer.get().unwrap().len() as u32, 0, 0..1);
    }
}
