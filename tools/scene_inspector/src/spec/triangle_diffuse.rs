//  TRIANGLE DIFFUSE.rs
//    by Lut99
//
//  Description:
//!   This file exists because I cannot yet figure out how to separate objects
//!   from materials in a rasterizer. I guess that not doing that, for now,
//!   will eventually show where the duplication lies and how to tackle it.
//

use raytracer::math::{Colour, Vec3};
use raytracer::specifications::{materials as rtm, objects as rto};

use super::Renderer;
use crate::gpu::Pipeline;
use crate::gpu::pipeline::{BufferAttachment, VertexBufferAttachment, VertexBufferDescriptor};


/***** HELPER FUNCTIONS *****/
#[inline(always)]
const fn colour_as_f32_array(c: Colour) -> [f32; 4] { [c.r as f32, c.g as f32, c.b as f32, c.a as f32] }

#[inline(always)]
const fn vec3_as_f32_array(v: Vec3) -> [f32; 3] { [v.x as f32, v.y as f32, v.z as f32] }

/// Split a face of four points into two triangles.
///
/// # Arguments
/// - `vs`: The list of vertices that are the points to split along.
///
/// # Returns
/// Two sets of vertices that make two triangles.
fn split_four_into_triangles(vs: [Vec3; 4]) -> [[Vec3; 3]; 2] {
    #[inline]
    const fn midpoint_of(p1: Vec3, p2: Vec3) -> Vec3 { Vec3::new(0.5 * (p1.x + p2.x), 0.5 * (p1.y + p2.y), 0.5 * (p1.z + p2.z)) }

    // The first triangle is the first three vertices
    let t1 = [vs[0], vs[1], vs[2]];

    // The second triangle is the line + the fourth point s.t. the fourth point is closest to it.
    // See: <https://stackoverflow.com/a/73431349/5270125>
    let axis = [(t1[0], t1[1]), (t1[1], t1[2]), (t1[0], t1[2])];
    let mut smallest_l: Option<(usize, f64)> = None;
    for (i, (p1, p2)) in axis.into_iter().enumerate() {
        let m = midpoint_of(p1, p2);
        let dist = (vs[3] - m).length2();
        if let Some((si, sd)) = &mut smallest_l {
            if dist < *sd {
                *si = i;
                *sd = dist;
            }
        } else {
            smallest_l = Some((i, dist));
        }
    }
    let smallest_i: usize = smallest_l.unwrap().0;
    [t1, [axis[smallest_i].0, axis[smallest_i].1, vs[3]]]
}





/***** AUXILLARY *****/
/// A single point in the list of triangles.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos:    [f32; 3],
    pub color:  [f32; 4],
    pub normal: [f32; 3],
}

// Constructors
impl Vertex {
    /// Manual constructor for initializing a vertex.
    ///
    /// # Arguments
    /// - `pos`: The position of this point.
    /// - `color`: The color of this point, as RGBA.
    /// - `normal`: A normal for this vertex.
    ///
    /// # Returns
    /// A new Vertex.
    pub const fn new(pos: [f32; 3], color: [f32; 4], normal: [f32; 3]) -> Self { Self { pos, color, normal } }

    /// Creates three vertices in one go from a [`rto::Triangle`].
    ///
    /// # Arguments
    /// - `triangle`: The [`rto::Triangle`] to create the vertices from.
    /// - `color`: An additional color to give to the triangles.
    ///
    /// # Returns
    /// A set of three new Vertices representing this triangle.
    #[inline]
    pub const fn from_triangle(triangle: rto::Triangle, color: [f32; 4]) -> [Self; 3] {
        // Compute the three positions
        let [pos0, pos1, pos2] =
            [vec3_as_f32_array(triangle.pos), vec3_as_f32_array(triangle.pos.add(triangle.u)), vec3_as_f32_array(triangle.pos.add(triangle.v))];
        // Compute the normal.
        // See: https://stackoverflow.com/a/6661242
        // For now, we will be cheap and just assume the face normal for all three vertices.
        let normal: [f32; 3] = vec3_as_f32_array(triangle.u.cross(triangle.v));
        // The color is given

        // Now return the three vertices
        [Self { pos: pos0, normal, color }, Self { pos: pos1, normal, color }, Self { pos: pos2, normal, color }]
    }
}

// GPU
impl Vertex {
    /// Returns the [`wgpu::VertexBufferLayout`] required to read this.
    #[inline]
    pub const fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode:    wgpu::VertexStepMode::Vertex,
            attributes:   &[
                wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32x3 },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; 3]>() + std::mem::size_of::<[f32; 4]>()) as wgpu::BufferAddress,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32x3,
                },
            ],
        }
    }
}





/***** LIBRARY *****/
/// A renderer for triangles with a diffuse material.
pub struct TriangleDiffuseRenderer {
    vertices: Vec<Vertex>,
}

// Constructors
impl TriangleDiffuseRenderer {
    /// Creates a new TriangleDiffuseRenderer that is empty.
    ///
    /// Add triangles later using [`TriangleDiffuseRenderer::push()`] and
    /// [`TriangleDiffuseRenderer::extend()`].
    ///
    /// # Returns
    /// A new TriangleDiffuseRenderer that is empty.
    #[inline(always)]
    pub const fn new() -> Self { Self { vertices: Vec::new() } }

    /// Creates a new TriangleDiffuseRenderer that is empty but has capacity for at least
    /// `capacity` vetices. Divide that by three to get the capacity for triangles.
    ///
    /// Add triangles later using [`TriangleDiffuseRenderer::push()`] and
    /// [`TriangleDiffuseRenderer::extend()`].
    ///
    /// # Arguments
    /// - `capacity`: After creation, the TriangleDiffuseRenderer will be able to hold at least
    ///   this much **vertices** before re-allocation is necessary, though it may be more.
    ///
    /// # Returns
    /// A new TriangleDiffuseRenderer that is empty.
    #[inline(always)]
    pub fn with_capacity(capacity: usize) -> Self { Self { vertices: Vec::with_capacity(capacity) } }
}

// Collection
impl TriangleDiffuseRenderer {
    /// Pushes a single vertex to the TriangleDiffuseRenderer.
    ///
    /// # Arguments
    /// - `v`: The [`Vertex`] to add.
    ///
    /// # Returns
    /// Self for chaining.
    #[inline(always)]
    pub fn push(&mut self, v: Vertex) -> &mut Self {
        self.vertices.push(v);
        self
    }

    /// Pushes a single vertex to the TriangleDiffuseRenderer.
    ///
    /// # Arguments
    /// - `t`: The [`Triangle`](rto::Triangle) to add.
    /// - `m`: The [`Diffuse`](rtm::Diffuse) material to set for these vertices.
    ///
    /// # Returns
    /// Self for chaining.
    #[inline]
    pub fn push_triangle_diffuse(&mut self, t: rto::Triangle, mat: rtm::Diffuse) -> &mut Self {
        self.vertices.extend(Vertex::from_triangle(t, colour_as_f32_array(mat.colour)));
        self
    }

    /// Pushes a single vertex to the TriangleDiffuseRenderer.
    ///
    /// # Arguments
    /// - `t`: The [`Triangle`](rto::Triangle) to add.
    /// - `m`: The [`Lambertian`](rtm::Lambertian) material to set for these vertices.
    ///
    /// # Returns
    /// Self for chaining.
    #[inline]
    pub fn push_triangle_lambertian(&mut self, t: rto::Triangle, mat: rtm::Lambertian) -> &mut Self {
        self.vertices.extend(Vertex::from_triangle(t, colour_as_f32_array(mat.colour)));
        self
    }

    /// Sick haxx: load quads, since we don't use the Quad Optimization:tm: in the rasterizer.
    ///
    /// # Arguments
    /// - `q`: The [`Quad`](rto::Quad) to add.
    /// - `m`: The [`Diffuse`](rtm::Diffuse) material to set for these vertices.
    ///
    /// # Returns
    /// Self for chaining.
    #[inline]
    pub fn push_quad_diffuse(&mut self, t: rto::Quad, mat: rtm::Diffuse) -> &mut Self {
        // Split into triangles
        let sides = split_four_into_triangles([t.pos, t.pos + t.u, t.pos + t.v, t.pos + t.v + t.u]);

        // Add the two of them
        let color = colour_as_f32_array(mat.colour);
        self.vertices
            .extend(Vertex::from_triangle(rto::Triangle { pos: sides[0][0], u: sides[0][1] - sides[0][0], v: sides[0][2] - sides[0][0] }, color));
        self.vertices
            .extend(Vertex::from_triangle(rto::Triangle { pos: sides[1][0], u: sides[1][1] - sides[1][0], v: sides[1][2] - sides[1][0] }, color));
        self
    }

    /// Sick haxx: load quads, since we don't use the Quad Optimization:tm: in the rasterizer.
    ///
    /// # Arguments
    /// - `q`: The [`Quad`](rto::Quad) to add.
    /// - `m`: The [`Lambertian`](rtm::Lambertian) material to set for these vertices.
    ///
    /// # Returns
    /// Self for chaining.
    #[inline]
    pub fn push_quad_lambertian(&mut self, t: rto::Quad, mat: rtm::Lambertian) -> &mut Self {
        // Split into triangles
        let sides = split_four_into_triangles([t.pos, t.pos + t.u, t.pos + t.v, t.pos + t.v + t.u]);

        // Add the two of them
        let color = colour_as_f32_array(mat.colour);
        self.vertices
            .extend(Vertex::from_triangle(rto::Triangle { pos: sides[0][0], u: sides[0][1] - sides[0][0], v: sides[0][2] - sides[0][0] }, color));
        self.vertices
            .extend(Vertex::from_triangle(rto::Triangle { pos: sides[1][0], u: sides[1][1] - sides[1][0], v: sides[1][2] - sides[1][0] }, color));
        self
    }
}

// Interfaces
impl Renderer for TriangleDiffuseRenderer {
    fn create_pipeline(&self, device: &wgpu::Device, surface_format: wgpu::TextureFormat, cam_bind_group_layout: &wgpu::BindGroupLayout) -> Pipeline {
        // Define the bind group layouts for this renderer
        let bind_group_layouts = &[Some(cam_bind_group_layout)];

        // Prepare the shaders
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label:  Some(&format!("triangle diffuse renderer shader module")),
            source: wgpu::ShaderSource::Wgsl(include_str!("./triangle_diffuse.wgsl").into()),
        });
        let vstate = wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(Vertex::desc())],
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
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        };

        // Define the buffers
        let vbuffer = VertexBufferAttachment {
            desc: VertexBufferDescriptor { label: "triangle diffuse renderer vertex buffer", len: self.vertices.len() as u32 },
            data: bytemuck::cast_slice(&self.vertices),
        };
        let buffers = [BufferAttachment::Camera];

        // Build the pipeline
        Pipeline::new("triangle diffuse renderer", device, bind_group_layouts, vstate, fstate, pstate, vbuffer, &buffers)
    }
}
