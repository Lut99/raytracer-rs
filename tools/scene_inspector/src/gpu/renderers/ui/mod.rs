//  UI RENDERER.rs
//    by Lut99
//
//  Description:
//!   Implements a pipeline for the eGUI overlay.
//

// Modules
mod ui;

// Imports
use std::collections::HashMap;
use std::sync::Arc;

use epaint::textures as epaintt;
use log::{debug, error, warn};
use smallvec::SmallVec;
pub use ui::{UiOutput, UiState};
use wgpu::util::DeviceExt as _;

use super::super::pipeline::Pipeline;
use super::super::texture::Depth;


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



// /// Prepares the inner size of a window using a window.
// ///
// /// From: <https://github.com/emilk/egui/blob/main/crates/egui-winit/src/lib.rs>
// fn get_window_screen_rect(ctx: &egui::Context, window: &winit::window::Window) -> Option<egui::Rect> {
//     // On Windows, a minimized window will have 0 width and height.
//     // See: https://github.com/rust-windowing/winit/issues/208
//     // This solves an issue where egui window positions would be changed when minimizing on Windows.
//     let screen_size_in_pixels = egui_winit::screen_size_in_pixels(window);
//     let screen_size_in_points = screen_size_in_pixels / egui_winit::pixels_per_point(ctx, window);
//
//     (screen_size_in_points.x > 0.0 && screen_size_in_points.y > 0.0).then(|| egui::Rect::from_min_size(egui::Pos2::ZERO, screen_size_in_points))
// }

/// Translates an eGUI rectangle to a wGPU rectangle we can clip with in a render pass.
///
/// Taken from: <https://github.com/emilk/egui/blob/main/crates/egui-wgpu/src/renderer.rs>
fn egui_rect_to_wgpu(rect: egui::Rect, pixels_per_point: f32, dims: (u32, u32)) -> (u32, u32, u32, u32) {
    // Transform clip rect to physical pixels:
    let clip_min_x = pixels_per_point * rect.min.x;
    let clip_min_y = pixels_per_point * rect.min.y;
    let clip_max_x = pixels_per_point * rect.max.x;
    let clip_max_y = pixels_per_point * rect.max.y;

    // Round to integer:
    let clip_min_x = clip_min_x.round() as u32;
    let clip_min_y = clip_min_y.round() as u32;
    let clip_max_x = clip_max_x.round() as u32;
    let clip_max_y = clip_max_y.round() as u32;

    // Clamp:
    let clip_min_x = clip_min_x.clamp(0, dims.0);
    let clip_min_y = clip_min_y.clamp(0, dims.1);
    let clip_max_x = clip_max_x.clamp(clip_min_x, dims.0);
    let clip_max_y = clip_max_y.clamp(clip_min_y, dims.1);

    (clip_min_x, clip_min_y, clip_max_x - clip_min_x, clip_max_y - clip_min_y)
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



/// Defines the locals sent to the GPU.
/// Idea from: <https://github.com/emilk/egui/blob/main/crates/egui-wgpu/src/egui.wgsl>
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
struct Locals {
    /// The width of the window.
    pub width: f32,
    /// The height of the window.
    pub height: f32,
    /// The DPI of the window.
    pub pixels_per_point: f32,
}





/***** LIBRARY *****/
pub struct UiRenderer {
    // eGUI
    /// The [`egui::Context`] to use for the UI.
    ctx:   egui::Context,
    /// The [`egui_winit`] state to use to process inputs.
    state: Option<egui_winit::State>,
    /// The UI state that is the mutable part of the UI.
    ui:    UiState,

    // GPU - locals
    /// The locals to sent to the GPU.
    locals: Locals,
    /// Buffer for the locals.
    locals_buffer: wgpu::Buffer,
    /// Bind group for the locals.
    locals_bind_group: wgpu::BindGroup,

    // GPU - other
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
    /// The pipeline to draw with _with_ textures.
    pipeline: Pipeline,
}

// State
impl UiRenderer {
    /// Cleans up resources in the state that must be destroyed first.
    ///
    /// See: <https://github.com/emilk/egui/issues/7369>
    #[inline(always)]
    pub fn cleanup(&mut self) { drop(self.state.take()); }
}

// Constructors
impl UiRenderer {
    /// Constructor for the UIRenderer.
    pub fn new(
        event_loop: &winit::event_loop::ActiveEventLoop,
        window: &winit::window::Window,
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
        ui: UiState,
    ) -> Self {
        /* EGUI PREPARATION */
        // Prepare the context with custom fonts
        let ctx = egui::Context::default();
        ctx.set_fonts({
            let mut fonts = egui::FontDefinitions::empty();
            fonts.font_data.insert("ubuntu_light".into(), Arc::new(egui::FontData::from_static(epaint_default_fonts::UBUNTU_LIGHT)));
            fonts.font_data.insert("emoji".into(), Arc::new(egui::FontData::from_static(epaint_default_fonts::NOTO_EMOJI_REGULAR)));
            fonts.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(0, "ubuntu_light".into());
            fonts.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(1, "emoji".into());
            fonts
        });

        // Prepare the state
        let limits = device.limits();
        let max_texture_size = limits.max_texture_dimension_1d.min(limits.max_texture_dimension_2d) as usize;
        debug!("Maximum texture size: {max_texture_size}");
        let mut state = egui_winit::State::new(
            ctx.clone(),
            egui::ViewportId::ROOT,
            &event_loop,
            Some(window.scale_factor() as f32),
            event_loop.system_theme(),
            Some(max_texture_size),
        );

        // Update the viewport info
        let input = state.egui_input_mut();
        egui_winit::update_viewport_info(input.viewports.get_mut(&input.viewport_id).unwrap(), &ctx, window, false);



        /* LOCALS */
        // Build the locals to share with the GPU
        let inner_size = window.inner_size();
        let locals = Locals { width: inner_size.width as f32, height: inner_size.height as f32, pixels_per_point: window.scale_factor() as f32 };

        // Put them in a buffer
        let locals_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label:   Some("ui locals bind group layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }],
        });
        let locals_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label:    Some("ui locals buffer"),
            contents: bytemuck::cast_slice(&[locals]),
            usage:    wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let locals_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label:   Some("ui locals bind group"),
            layout:  &locals_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding:  0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &locals_buffer, offset: 0, size: None }),
            }],
        });



        /* TEXTURES */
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



        /* PIPELINE */
        // Prepare the pipeline shaders for the textured pipeline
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
                blend:      Some(wgpu::BlendState::ALPHA_BLENDING),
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

        // Prepare the depth stencil state
        let dstate = Some(wgpu::DepthStencilState {
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            ..Depth::depth_stencil_state()
        });

        let pipeline = Pipeline::with_dstate(
            "ui renderer",
            device,
            &[Some(&locals_bind_group_layout), Some(&tex_bind_group_layout)],
            vstate,
            fstate,
            pstate,
            dstate,
        );



        /* SELF */
        // Done
        Self {
            ctx,
            state: Some(state),
            ui,

            locals,
            locals_buffer,
            locals_bind_group,

            tex_bind_group_layout,
            samplers,
            texs: HashMap::new(),
            vbuffer: (None, 0),
            ibuffer: (None, 0),
            pipeline,
        }
    }
}

// GPU
impl UiRenderer {
    #[inline(always)]
    pub fn on_window_event(&mut self, window: &winit::window::Window, event: &winit::event::WindowEvent) -> egui_winit::EventResponse {
        // NOTE: If the parent has already cleaned the s tate up, then there's not much to do anymore...
        let Some(state) = &mut self.state else { return egui_winit::EventResponse { consumed: false, repaint: false } };
        state.on_window_event(window, event)
    }

    #[inline(always)]
    pub fn handle_focus_change(&mut self, focused: bool) { self.ui.handle_focus_change(focused); }

    pub fn resize(&mut self, window: &winit::window::Window, queue: &wgpu::Queue) {
        // NOTE: If the parent has already cleaned the s tate up, then there's not much to do anymore...
        let Some(state) = &mut self.state else { return };

        // Update the viewport information
        let input = state.egui_input_mut();
        egui_winit::update_viewport_info(input.viewports.entry(input.viewport_id).or_default(), &self.ctx, window, false);

        // Update the locals shared with the GPU
        let inner_size = window.inner_size();
        self.locals.width = inner_size.width as f32;
        self.locals.height = inner_size.height as f32;
        self.locals.pixels_per_point = window.scale_factor() as f32;
        queue.write_buffer(&self.locals_buffer, 0, bytemuck::cast_slice(&[self.locals]));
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
                        format: wgpu::TextureFormat::Rgba8Unorm,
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

    fn handle_platform_output(&mut self, output: egui::PlatformOutput) {
        for cmd in output.commands {
            match cmd {
                egui::OutputCommand::CopyImage(_) => continue,
                egui::OutputCommand::CopyText(_) => continue,
                egui::OutputCommand::OpenUrl(_) => continue,
                egui::OutputCommand::TextSelectionSettled(_) => continue,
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
        // Attach the locals bind group
        pass.set_bind_group(0, &self.locals_bind_group, &[]);

        // Handle all of the outputted primitives
        for p in primitives {
            let egui::ClippedPrimitive { primitive, clip_rect } = p;

            // Render only the clipped rectangle
            // Taken from: <https://github.com/emilk/egui/blob/main/crates/egui-wgpu/src/renderer.rs>
            let (rx, ry, rw, rh) = egui_rect_to_wgpu(clip_rect, self.locals.pixels_per_point, (self.locals.width as u32, self.locals.height as u32));
            if rw == 0 || rh == 0 {
                // Skip rendering zero-sized clip areas
                continue;
            }
            pass.set_scissor_rect(rx, ry, rw, rh);

            // Continue unwrappig
            match primitive {
                epaint::Primitive::Mesh(mesh) => {
                    /* RESOURCES */
                    // Get the texture
                    let Some((_, bind_group)) = self.texs.get(&mesh.texture_id) else {
                        error!("Unknown texture ID {:?} requested by eGUI", mesh.texture_id);
                        continue;
                    };

                    // Attach the texture to the render pass
                    pass.set_bind_group(1, bind_group, &[]);

                    // Set the pipeline and remember we're writing textured
                    self.pipeline.record_on(pass);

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
    pub fn record_on(
        &mut self,
        window: &winit::window::Window,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        pass: &mut wgpu::RenderPass<'_>,
    ) -> UiOutput {
        // NOTE: If the parent has already cleaned the s tate up, then there's not much to do anymore...
        let mut out = UiOutput::new();
        let Some(state) = &mut self.state else { return out };

        /* DRAW */
        // Hit the draw call
        let input = state.take_egui_input(window);
        let mut full_output = self.ctx.run_ui(input, |ui| {
            // egui::CentralPanel::default()
            //     .frame(egui::Frame::new().fill(egui::Color32::TRANSPARENT).inner_margin(5.0))
            //     .show(ui, |ui| Self::draw_ui(ui));
            out = Self::draw_ui(&mut self.ui, ui);
        });

        /* OUTPUT */
        // Handle the texture updates #1
        self.update_texs_set(device, queue, full_output.textures_delta.set.drain());

        // Paint the resources
        self.handle_platform_output(full_output.platform_output);
        self.draw(device, queue, pass, self.ctx.tessellate(full_output.shapes, full_output.pixels_per_point));

        // Handle the texture updates #2
        self.update_texs_free(full_output.textures_delta.free.drain());
        out
    }
}
