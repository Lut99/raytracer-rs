//  UI RENDERER.rs
//    by Lut99
//
//  Description:
//!   Implements a pipeline for the eGUI overlay.
//

use std::collections::HashMap;

use epaint::textures as epaintt;
use log::{debug, error, warn};
use smallvec::SmallVec;

use super::super::pipeline::Pipeline;


/***** HELPER FUNCTIONS *****/
fn epaint_filter_to_wgpu(filter: epaintt::TextureFilter) -> wgpu::FilterMode {
    match filter {
        epaintt::TextureFilter::Linear => wgpu::FilterMode::Linear,
        epaintt::TextureFilter::Nearest => wgpu::FilterMode::Nearest,
    }
}

fn epaint_wrap_mode_to_wgpu(wrap: epaintt::TextureWrapMode) -> wgpu::AddressMode {
    match wrap {
        epaintt::TextureWrapMode::ClampToEdge => wgpu::AddressMode::ClampToEdge,
        epaintt::TextureWrapMode::MirroredRepeat => wgpu::AddressMode::MirrorRepeat,
        epaintt::TextureWrapMode::Repeat => wgpu::AddressMode::Repeat,
    }
}

fn epaint_mipmap_to_wgpu(mipmap: Option<epaintt::TextureFilter>) -> wgpu::MipmapFilterMode {
    match mipmap {
        None => wgpu::MipmapFilterMode::Linear,
        Some(epaintt::TextureFilter::Linear) => wgpu::MipmapFilterMode::Linear,
        Some(epaintt::TextureFilter::Nearest) => wgpu::MipmapFilterMode::Nearest,
    }
}





/***** HELPERS *****/
/// Yields all of [`epaint`]'s [`epaintt::TextureFilter`]s.
struct Filters;
impl IntoIterator for Filters {
    type Item = epaintt::TextureFilter;
    type IntoIter = std::array::IntoIter<epaintt::TextureFilter, 2>;
    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter { [epaintt::TextureFilter::Linear, epaintt::TextureFilter::Nearest].into_iter() }
}

/// Yields all of [`epaint`]'s [`epaintt::TextureWrapMode`]s.
struct WrapModes;
impl IntoIterator for WrapModes {
    type Item = epaintt::TextureWrapMode;
    type IntoIter = std::array::IntoIter<epaintt::TextureWrapMode, 3>;
    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        [epaintt::TextureWrapMode::ClampToEdge, epaintt::TextureWrapMode::MirroredRepeat, epaintt::TextureWrapMode::Repeat].into_iter()
    }
}

/// Yields all of [`epaint`]'s [`epaintt::TextureFilter`]s for the mipmap options.
struct Mipmaps;
impl IntoIterator for Mipmaps {
    type Item = Option<epaintt::TextureFilter>;
    type IntoIter = std::array::IntoIter<Option<epaintt::TextureFilter>, 3>;
    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter { [None, Some(epaintt::TextureFilter::Linear), Some(epaintt::TextureFilter::Nearest)].into_iter() }
}





/***** LIBRARY *****/
pub struct UiRenderer {
    // eGUI
    /// The eGUI context to render with.
    ctx:   egui::Context,
    /// The raw input collected to render.
    input: egui::RawInput,

    // GPU
    /// Bind group layout for textures.
    tex_bind_group_layout: wgpu::BindGroupLayout,
    /// Samplers used by all possible requested eGUI configurations
    samplers: HashMap<(epaintt::TextureFilter, epaintt::TextureFilter, epaintt::TextureWrapMode, Option<epaintt::TextureFilter>), wgpu::Sampler>,
    /// Any textures pushed to us by eGUI last frame.
    texs: HashMap<epaint::TextureId, (wgpu::Texture, wgpu::BindGroup)>,
    /// Buffered vertex buffer, to avoid allocating more than necessary.
    vbuffer: (Option<wgpu::Buffer>, usize),
    /// Buffered index buffer, to avoid allocating more than necessary.
    ibuffer: (Option<wgpu::Buffer>, usize),
    /// The pipeline to draw with _without_ textures.
    pipeline: Pipeline,
    /// The pipeline to draw with _with_ textures.
    pipeline_textured: Pipeline,
}

// Constructors
impl UiRenderer {
    /// Constructor for the UIRenderer.
    pub fn new(device: &wgpu::Device, surface_format: wgpu::TextureFormat) -> Self {
        // Process into a new raw input
        let input = egui::RawInput { ..Default::default() };



        // Prepare the bind group layout for textures
        let tex_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label:   Some("ui texture bind group layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type:    wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled:   false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        // Prepare the samplers
        let mut samplers = HashMap::new();
        for mag_filter in Filters {
            for min_filter in Filters {
                for wrap_mode in WrapModes {
                    for mipmap in Mipmaps {
                        samplers.insert(
                            (mag_filter, min_filter, wrap_mode, mipmap),
                            device.create_sampler(&wgpu::SamplerDescriptor {
                                label: Some(&format!("ui sampler {mag_filter:?} {min_filter:?} {wrap_mode:?}")),
                                address_mode_u: epaint_wrap_mode_to_wgpu(wrap_mode),
                                address_mode_v: epaint_wrap_mode_to_wgpu(wrap_mode),
                                address_mode_w: epaint_wrap_mode_to_wgpu(wrap_mode),
                                mag_filter: epaint_filter_to_wgpu(mag_filter),
                                min_filter: epaint_filter_to_wgpu(min_filter),
                                mipmap_filter: epaint_mipmap_to_wgpu(mipmap),
                                ..Default::default()
                            }),
                        );
                    }
                }
            }
        }



        // Prepare the pipeline shaders for the untextured pipeline
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label:  Some("ui renderer shader module"),
            source: wgpu::ShaderSource::Wgsl(include_str!("./ui.wgsl").into()),
        });

        // Prepare the vertex state
        let vstate = wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<epaint::Vertex>() as u64,
                step_mode:    wgpu::VertexStepMode::Vertex,
                attributes:   &[
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 0, shader_location: 0 },
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x2,
                        offset: std::mem::size_of::<epaint::Pos2>() as u64,
                        shader_location: 1,
                    },
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Uint32,
                        offset: std::mem::size_of::<epaint::Pos2>() as u64 + std::mem::size_of::<epaint::Pos2>() as u64,
                        shader_location: 2,
                    },
                ],
            })],
        };

        // Prepare the fragment state
        let fstate = Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format:     surface_format,
                blend:      Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        });

        // Prepare the primitive state
        let pstate = wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None, // See <https://docs.rs/epaint/latest/epaint/struct.Mesh.html#structfield.indices>
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        };

        let pipeline = Pipeline::new("ui untextured renderer", device, &[], vstate, fstate, pstate);



        // Prepare the pipeline shaders for the textured pipeline
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label:  Some("ui renderer shader module"),
            source: wgpu::ShaderSource::Wgsl(include_str!("./ui_textured.wgsl").into()),
        });

        // Prepare the vertex state
        let vstate = wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<epaint::Vertex>() as u64,
                step_mode:    wgpu::VertexStepMode::Vertex,
                attributes:   &[
                    wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 0, shader_location: 0 },
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x2,
                        offset: std::mem::size_of::<epaint::Pos2>() as u64,
                        shader_location: 1,
                    },
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Uint32,
                        offset: std::mem::size_of::<epaint::Pos2>() as u64 + std::mem::size_of::<epaint::Pos2>() as u64,
                        shader_location: 2,
                    },
                ],
            })],
        };

        // Prepare the fragment state
        let fstate = Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format:     surface_format,
                blend:      Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        });

        // Prepare the primitive state
        let pstate = wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None, // See <https://docs.rs/epaint/latest/epaint/struct.Mesh.html#structfield.indices>
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        };

        let pipeline_textured = Pipeline::new("ui textured renderer", device, &[Some(&tex_bind_group_layout)], vstate, fstate, pstate);



        // Done
        Self {
            ctx: Default::default(),
            input,

            tex_bind_group_layout,
            samplers,
            texs: HashMap::new(),
            vbuffer: (None, 0),
            ibuffer: (None, 0),
            pipeline,
            pipeline_textured,
        }
    }
}

// GPU
impl UiRenderer {
    pub fn resize(&mut self, dims: (u32, u32)) {
        self.input.screen_rect = Some(egui::Rect { min: Default::default(), max: egui::Pos2::new(dims.0 as f32, dims.1 as f32) })
    }



    fn update_texs_set(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        upd: impl IntoIterator<Item = (epaint::TextureId, SmallVec<[epaint::ImageDelta; 1]>)>,
    ) {
        for (id, upds) in upd {
            for upd in upds {
                // Collect information about the new texture
                let epaint::ImageData::Color(color) = upd.image.clone();
                let (width, height) = (color.width() as u32, color.height() as u32);
                let sampler_select = (upd.options.magnification, upd.options.minification, upd.options.wrap_mode, upd.options.mipmap_mode);

                // Do different things depending on whether we're fully overwriting or not
                if upd.is_whole() {
                    // Allocate a new buffer
                    let tex_size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
                    let tex = device.create_texture(&wgpu::TextureDescriptor {
                        label: Some(&format!("egui texture {id:?}")),
                        size: tex_size,
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: wgpu::TextureFormat::Rgba8UnormSrgb,
                        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                        view_formats: &[],
                    });

                    // Write the image data to the buffer
                    queue.write_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture:   &tex,
                            mip_level: 0,
                            origin:    wgpu::Origin3d::ZERO,
                            aspect:    wgpu::TextureAspect::All,
                        },
                        bytemuck::cast_slice(color.pixels()),
                        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * width), rows_per_image: Some(height) },
                        tex_size,
                    );

                    // Build a bind group out of that, the sampler and a view
                    let sampler = self.samplers.get(&sampler_select).unwrap();
                    let view =
                        tex.create_view(&wgpu::TextureViewDescriptor { label: Some(&format!("egui texture view {id:?}")), ..Default::default() });
                    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label:   Some(&format!("egu texture bind group {id:?}")),
                        layout:  &self.tex_bind_group_layout,
                        entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }, wgpu::BindGroupEntry {
                            binding:  1,
                            resource: wgpu::BindingResource::Sampler(sampler),
                        }],
                    });

                    // Store the result for later use!
                    if self.texs.insert(id, (tex, bind_group)).is_some() {
                        debug!("Free'd egui texture {id:?}");
                    }
                    debug!("Added egui texture {id:?}");
                } else {
                    // Get the update pos & current texture
                    let Some((tex, _)) = self.texs.get(&id) else {
                        error!("eGUI requested partial update on non-existing texture {id:?}");
                        continue;
                    };
                    // TODO: Maybe reversed order?
                    let Some([x, y]) = upd.pos else {
                        error!("eGUI requested partial update on texture {id:?} but refused to give us position information");
                        continue;
                    };

                    // Write the updated image data to the buffer
                    queue.write_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture:   tex,
                            mip_level: 0,
                            origin:    wgpu::Origin3d { x: x as u32, y: y as u32, z: 0 },
                            aspect:    wgpu::TextureAspect::All,
                        },
                        bytemuck::cast_slice(color.pixels()),
                        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * width), rows_per_image: Some(height) },
                        wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                    );
                    debug!("Updated egui texture {id:?}");
                }
            }
        }
    }

    fn update_texs_free(&mut self, upd: impl IntoIterator<Item = epaint::TextureId>) {
        for id in upd {
            if self.texs.remove(&id).is_some() {
                debug!("Free'd egui texture {id:?}");
            }
        }
    }



    fn draw(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, pass: &mut wgpu::RenderPass<'_>, primitives: Vec<epaint::ClippedPrimitive>) {
        for p in primitives {
            match p.primitive {
                epaint::Primitive::Mesh(mesh) => {
                    /* RESOURCES */
                    // Get the texture
                    // if mesh.texture_id != epaint::TextureId::Managed(0) {
                    let Some((_, bind_group)) = self.texs.get(&mesh.texture_id) else {
                        error!("Unknown texture ID {:?} requested by eGUI", mesh.texture_id);
                        continue;
                    };

                    // Attach the texture to the render pass
                    pass.set_bind_group(0, bind_group, &[]);

                    // Set the pipeline and remember we're writing textured
                    self.pipeline_textured.record_on(pass);
                    // } else {
                    //     // Set the non-textured pipeline for this draw call
                    //     self.pipeline.record_on(pass);
                    // }

                    /* VERTEX */
                    // Check if we need to (re-)allocate the vertex buffer
                    let vbytelen: u64 = std::mem::size_of::<epaint::Vertex>() as u64 * mesh.vertices.len() as u64;
                    if mesh.vertices.len() > self.vbuffer.1 {
                        self.vbuffer.0 = Some(device.create_buffer(&wgpu::BufferDescriptor {
                            label: Some("egui vertex buffer"),
                            size: vbytelen,
                            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                            mapped_at_creation: false,
                        }));
                        self.vbuffer.1 = mesh.vertices.len();
                    }
                    let Some(vbuffer) = &self.vbuffer.0 else { unreachable!() };

                    // Send the vertices to the GPU & bind them
                    queue.write_buffer(vbuffer, 0 as wgpu::BufferAddress, bytemuck::cast_slice(mesh.vertices.as_slice()));
                    pass.set_vertex_buffer(0, vbuffer.slice(..vbytelen));

                    /* INDEX */
                    // Check if we need to (re-)allocate the vertex buffer
                    let ibytelen: u64 = std::mem::size_of::<u32>() as u64 * mesh.indices.len() as u64;
                    if mesh.indices.len() > self.ibuffer.1 {
                        self.ibuffer.0 = Some(device.create_buffer(&wgpu::BufferDescriptor {
                            label: Some("egui index buffer"),
                            size: vbytelen,
                            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                            mapped_at_creation: false,
                        }));
                        self.ibuffer.1 = mesh.indices.len();
                    }
                    let Some(ibuffer) = &self.ibuffer.0 else { unreachable!() };

                    // Send the indices to the GPU & bind them
                    queue.write_buffer(ibuffer, 0 as wgpu::BufferAddress, bytemuck::cast_slice(mesh.indices.as_slice()));
                    pass.set_index_buffer(ibuffer.slice(..ibytelen), wgpu::IndexFormat::Uint32);

                    /* DRAW */
                    pass.draw_indexed(0..mesh.indices.len() as u32, 0, 0..1);
                },
                epaint::Primitive::Callback(_) => warn!("Dunno what to do with an epaint::Primitive::Callback ¯\\_(ツ)_/¯"),
                epaint::Primitive::Clear(_) => unreachable!(), // Promised to me by `ClippedPrimitive::primitive`
            }
        }
    }



    /// Records this renderer's stuff onto a render pass.
    pub fn record_on(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, pass: &mut wgpu::RenderPass<'_>) {
        /* DRAW */
        let mut full_output = self.ctx.run_ui(self.input.clone(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.label("Hello world!");
                if ui.button("Click me").clicked() {
                    // take some action here
                }
            });
        });

        /* OUTPUT */
        // Handle the texture updates #1
        self.update_texs_set(device, queue, full_output.textures_delta.set.drain());

        // Paint the resources
        // handle_platform_output(full_output.platform_output);
        self.draw(device, queue, pass, self.ctx.tessellate(full_output.shapes, full_output.pixels_per_point));

        // Handle the texture updates #2
        self.update_texs_free(full_output.textures_delta.free.drain());
    }
}
