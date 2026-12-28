//  CAMERA RENDERER.rs
//    by Lut99
//
//  Description:
//!   Implements a one-off pipeline for showing the camera's viewbox in the
//!   world.
//

use image::GenericImageView as _;
use wgpu::util::DeviceExt as _;

use super::super::pipeline::Pipeline;
use crate::math::Camera;


/***** CONSTANTS *****/
const CAMERA_OBJ: &'static [u8] = include_bytes!("../../../data/enhanced_camera/EnhancedCamera.obj");
const CAMERA_MTL: &'static [u8] = include_bytes!("../../../data/enhanced_camera/EnhancedCamera.mtl");
const CAMERA_FINAL_BASE_COLOR: &'static [u8] = include_bytes!("../../../data/enhanced_camera/textures/CameraFinal_baseColor.png");
const CAMERA_LOW_FINAL_BASE_COLOR: &'static [u8] = include_bytes!("../../../data/enhanced_camera/textures/cameralowFINAL_baseColor.png");

const INDICES: [u16; 16] = [0, 1, 1, 3, 3, 2, 2, 0, 0, 4, 1, 4, 2, 4, 3, 4];





/***** HELPER FUNCTIONS *****/
/// Loads an embedded PNG as a wgpu Texture.
fn load_embedded_texture(device: &wgpu::Device, queue: &wgpu::Queue, data: &'static [u8]) -> wgpu::TextureView {
    // Load the in-memory thing from PNG
    let image = image::load_from_memory_with_format(data, image::ImageFormat::Png)
        .unwrap_or_else(|err| panic!("Failed to parse camera texture as PNG: {err}"));
    let dims = image.dimensions();

    // Create a GPU texture out of this
    let tex_size = wgpu::Extent3d { width: dims.0, height: dims.1, depth_or_array_layers: 1 };
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("camera renderer camera texture"),
        size: tex_size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        image.as_bytes(),
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * dims.0), rows_per_image: Some(dims.1) },
        tex_size,
    );
    tex.create_view(&wgpu::TextureViewDescriptor { label: Some("camera renderer camera texture view"), ..Default::default() })
}





/***** AUXILLARY *****/
/// Camera vertex.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraVertex {
    /// The position of the vertex.
    pos:    [f32; 3],
    /// The normal of the vertex.
    normal: [f32; 3],
    /// The texture coordinate of the vertex.
    ///
    /// Anything 0..1 is the first texture, 1..2 the second, 2..3 the (non-existing) emissive texture and 3..4 error.
    tex:    [f32; 2],
}

impl CameraVertex {
    /// Returns the [`wgpu::VertexBufferLayout`] required to read this.
    #[inline]
    pub const fn desc() -> wgpu::VertexBufferLayout<'static> {
        const ATTRIBUTES: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<CameraVertex>() as wgpu::BufferAddress,
            step_mode:    wgpu::VertexStepMode::Vertex,
            attributes:   &ATTRIBUTES,
        }
    }
}





/***** LIBRARY *****/
pub struct CameraRenderer {
    viewport_vertices:   wgpu::Buffer,
    viewport_indices:    wgpu::Buffer,
    viewport_pipeline:   Pipeline,
    camera_vertices:     wgpu::Buffer,
    camera_vertices_len: u32,
    camera_uniform:      wgpu::BindGroup,
    camera_pipeline:     Pipeline,
}

// Constructor
impl CameraRenderer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, surface_format: wgpu::TextureFormat, cam: &Camera) -> Self {
        /* VIEWPORT */
        // Compute the viewport
        let viewport = cam.viewport_mat3();
        let vertices = [
            // Main square
            viewport.x.as_f32(),
            (viewport.x + viewport.y).as_f32(),
            (viewport.x + viewport.z).as_f32(),
            (viewport.x + viewport.y + viewport.z).as_f32(),
            // Original lookat
            cam.lookfrom.as_f32(),
        ];

        // Prepare the vertex & index buffers
        let viewport_vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label:    Some("camera renderer viewport vertex buffer"),
            contents: bytemuck::cast_slice(&vertices),
            usage:    wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });
        let viewport_indices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label:    Some("camera renderer viewport index buffer"),
            contents: bytemuck::cast_slice(&INDICES),
            usage:    wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
        });

        // Prepare the shaders
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label:  Some(&format!("camera renderer viewport shader module")),
            source: wgpu::ShaderSource::Wgsl(include_str!("./camera.wgsl").into()),
        });
        let vstate = wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                step_mode:    wgpu::VertexStepMode::Vertex,
                attributes:   &[wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32x3 }],
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        };
        let fstate = Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main_viewport"),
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

        // Build the pipeline
        let viewport_pipeline = Pipeline::new("camera renderer viewport pipeline", device, &[Some(cam.bind_group_layout())], vstate, fstate, pstate);



        /* CAMERA */
        // Load the object and materials, first
        let obj = obj::Obj::from_reader(CAMERA_OBJ).unwrap_or_else(|err| panic!("Failed to parse camera .obj file: {err}"));
        let mtl = mtllib::Mtl::from_reader(CAMERA_MTL).unwrap_or_else(|err| panic!("Failed to parse camera .mtllib file: {err}"));

        // Prepare the bind group layout for the resources for the camera.
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label:   Some("camera renderer camera bind group layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type:    wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled:   false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type:    wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled:   false,
                    },
                    count: None,
                },
            ],
        });

        // Put the loaded objects in buffers
        let mut vs = Vec::<CameraVertex>::with_capacity(
            obj.objs.values().map(|o| o.faces.iter().map(|g| g.faces.iter().map(|f| f.elems.len()).sum::<usize>()).sum::<usize>()).sum::<usize>(),
        );
        for (_, obj) in obj.objs {
            for group in obj.faces {
                let tex_boost = if group.material.as_ref().map(String::as_str) == Some("CameraFinal") {
                    0.0
                } else if group.material.as_ref().map(String::as_str) == Some("cameralowFINAL") {
                    1.0
                } else if group.material.as_ref().map(String::as_str) == Some("lightning000") {
                    2.0
                } else if group.material.is_none() {
                    3.0
                } else {
                    panic!("Unknown material {:?}", group.material);
                };
                for face in group.faces {
                    for point in face.elems {
                        // Load the individual points
                        let vertex = obj.vertices[if point.vertex >= 0 {
                            point.vertex.saturating_sub(1) as usize
                        } else {
                            (obj.vertices.len() as isize + point.vertex) as usize
                        }];
                        let normal = point
                            .normal
                            .map(|n| obj.normals[if n >= 0 { n.saturating_sub(1) as usize } else { (obj.normals.len() as isize + n) as usize }])
                            .unwrap();
                        let tex = point
                            .texture_coord
                            .map(|t| {
                                obj.texture_coords
                                    [if t >= 0 { t.saturating_sub(1) as usize } else { (obj.texture_coords.len() as isize + t) as usize }]
                            })
                            .unwrap();

                        // Store them as a camera vertex
                        vs.push(CameraVertex {
                            pos:    [vertex.x as f32, vertex.y as f32, vertex.z as f32],
                            normal: [normal.x as f32, normal.y as f32, normal.z as f32],
                            tex:    [tex_boost + tex.u as f32, tex_boost + tex.v as f32],
                        })
                    }
                }
            }
        }
        let camera_vertices_len: u32 = vs.len() as u32;
        let camera_vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label:    Some("camera renderer camera vertex buffer"),
            contents: bytemuck::cast_slice(&vs),
            usage:    wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });

        // Load the textures
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("camera renderer camera sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let tex_base = load_embedded_texture(device, queue, CAMERA_FINAL_BASE_COLOR);
        let tex_low_base = load_embedded_texture(device, queue, CAMERA_LOW_FINAL_BASE_COLOR);
        let camera_uniform = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label:   Some("camera renderer camera bind group"),
            layout:  &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::Sampler(&sampler) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&tex_base) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&tex_low_base) },
            ],
        });

        let vstate = wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(CameraVertex::desc())],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        };
        let fstate = Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main_camera"),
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

        // Build the pipeline
        let camera_pipeline = Pipeline::new(
            "camera renderer camera pipeline",
            device,
            &[Some(cam.bind_group_layout()), Some(&bind_group_layout)],
            vstate,
            fstate,
            pstate,
        );



        // Build the pipeline, and, therefor, self
        Self { viewport_vertices, viewport_indices, viewport_pipeline, camera_vertices, camera_vertices_len, camera_uniform, camera_pipeline }
    }
}

// GPU
impl CameraRenderer {
    /// Records the draw call of the camera renderer on the pipeline.
    pub fn record_on(&self, cam: &Camera, pass: &mut wgpu::RenderPass<'_>) {
        // Viewport
        self.viewport_pipeline.record_on(pass);
        pass.set_bind_group(0, cam.bind_group(), &[]);
        pass.set_vertex_buffer(0, self.viewport_vertices.slice(..));
        pass.set_index_buffer(self.viewport_indices.slice(..), wgpu::IndexFormat::Uint16);
        pass.draw_indexed(0..INDICES.len() as u32, 0, 0..1);

        // Camera
        self.camera_pipeline.record_on(pass);
        pass.set_bind_group(1, &self.camera_uniform, &[]);
        pass.set_vertex_buffer(0, self.camera_vertices.slice(..));
        pass.draw(0..self.camera_vertices_len, 0..1);
    }
}
