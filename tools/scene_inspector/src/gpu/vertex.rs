//  VERTEX.rs
//    by Lut99
//
//  Description:
//!   Defines a renderable vertex.
//

use raytracer::math::Vec3;
use raytracer::specifications::objects as rto;


/***** HELPER FUNCTIONS *****/
#[inline(always)]
const fn vec3_as_f32_array(v: Vec3) -> [f32; 3] { [v.x as f32, v.y as f32, v.z as f32] }

#[inline]
const fn process_quad(vs: [Vec3; 4]) -> ([Vertex; 4], [u16; 6]) {
    // Compute the normal. Note that this is the same for both triangles as they are within the
    // same plane.
    // See: https://stackoverflow.com/a/6661242
    // For now, we will be cheap and just assume the face normal for all three vertices.
    let normal = vec3_as_f32_array((vs[1].sub(vs[0])).cross(vs[2].sub(vs[0])));

    // Now return the four vertices + six indices
    (
        [
            Vertex { pos: vec3_as_f32_array(vs[0]), normal },
            Vertex { pos: vec3_as_f32_array(vs[1]), normal },
            Vertex { pos: vec3_as_f32_array(vs[2]), normal },
            Vertex { pos: vec3_as_f32_array(vs[3]), normal },
        ],
        [0, 1, 2, 1, 3, 2],
    )
}





/***** LIBRARY *****/
/// A single point in the list of triangles.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos:    [f32; 3],
    pub normal: [f32; 3],
}

// Constructors
impl Vertex {
    /// Manual constructor for initializing a vertex.
    ///
    /// # Arguments
    /// - `pos`: The position of this point.
    /// - `normal`: A normal for this vertex.
    ///
    /// # Returns
    /// A new Vertex.
    pub const fn new(pos: [f32; 3], normal: [f32; 3]) -> Self { Self { pos, normal } }
}

// Box
impl Vertex {
    /// Creates a whole bunch of vertices in one go from a [`rto::Box`].
    ///
    /// Note that this function returns more vertices than there strictly are points; this because
    /// every face has hard normal boundaries.
    ///
    /// # Arguments
    /// - `boxed`: The [`rto::Box`] to create the vertices from.
    ///
    /// # Returns
    /// - A set of four new Vertices; and
    /// - A set of six indices describing how to tie those vertices into two quads.
    pub fn from_box(boxed: rto::Box) -> ([Self; 24], [u16; 36]) {
        // Art credits: https://www.asciiart.eu/art/bc22259299373503
        //          7 +--------------+ 8
        //           /|             /|
        //          / |            / |
        //       5 *--+-----------* 6|
        //         |  |           |  |
        //         |  |           |  |
        //         |  |           |  |                 +   +
        //         |3 +-----------+--+ 4               |  /
        //         | /            | /                  y z
        //         |/             |/                   |/
        // M.G.  1 *--------------* 2                   --x--+

        // Compute the eight points
        let [p1, p2, p3, p4, p5, p6, p7, p8] = [
            Vec3::new(boxed.aabb.x.min(), boxed.aabb.y.min(), boxed.aabb.z.min()), // 1
            Vec3::new(boxed.aabb.x.max(), boxed.aabb.y.min(), boxed.aabb.z.min()), // 2
            Vec3::new(boxed.aabb.x.min(), boxed.aabb.y.min(), boxed.aabb.z.max()), // 3
            Vec3::new(boxed.aabb.x.max(), boxed.aabb.y.min(), boxed.aabb.z.max()), // 4
            Vec3::new(boxed.aabb.x.min(), boxed.aabb.y.max(), boxed.aabb.z.min()), // 5
            Vec3::new(boxed.aabb.x.max(), boxed.aabb.y.max(), boxed.aabb.z.min()), // 6
            Vec3::new(boxed.aabb.x.min(), boxed.aabb.y.max(), boxed.aabb.z.max()), // 7
            Vec3::new(boxed.aabb.x.max(), boxed.aabb.y.max(), boxed.aabb.z.max()), // 8
        ];

        // Compute the six quads
        let quads = [
            process_quad([p1, p2, p3, p4]),
            process_quad([p1, p3, p5, p7]),
            process_quad([p1, p2, p5, p6]),
            process_quad([p2, p4, p6, p8]),
            process_quad([p3, p4, p7, p8]),
            process_quad([p5, p6, p7, p8]),
        ];

        // Combine their answers in one giant list
        (
            [
                quads[0].0[0],
                quads[0].0[1],
                quads[0].0[2],
                quads[0].0[3],
                quads[1].0[0],
                quads[1].0[1],
                quads[1].0[2],
                quads[1].0[3],
                quads[2].0[0],
                quads[2].0[1],
                quads[2].0[2],
                quads[2].0[3],
                quads[3].0[0],
                quads[3].0[1],
                quads[3].0[2],
                quads[3].0[3],
                quads[4].0[0],
                quads[4].0[1],
                quads[4].0[2],
                quads[4].0[3],
                quads[5].0[0],
                quads[5].0[1],
                quads[5].0[2],
                quads[5].0[3],
            ],
            [
                quads[0].1[0],
                quads[0].1[1],
                quads[0].1[2],
                quads[0].1[3],
                quads[0].1[4],
                quads[0].1[5],
                quads[1].1[0],
                quads[1].1[1],
                quads[1].1[2],
                quads[1].1[3],
                quads[1].1[4],
                quads[1].1[5],
                quads[2].1[0],
                quads[2].1[1],
                quads[2].1[2],
                quads[2].1[3],
                quads[2].1[4],
                quads[2].1[5],
                quads[3].1[0],
                quads[3].1[1],
                quads[3].1[2],
                quads[3].1[3],
                quads[3].1[4],
                quads[3].1[5],
                quads[4].1[0],
                quads[4].1[1],
                quads[4].1[2],
                quads[4].1[3],
                quads[4].1[4],
                quads[4].1[5],
                quads[5].1[0],
                quads[5].1[1],
                quads[5].1[2],
                quads[5].1[3],
                quads[5].1[4],
                quads[5].1[5],
            ],
        )
    }
}

// Quads
impl Vertex {
    /// Creates four vertices in one go from a [`rto::Quad`].
    ///
    /// Note that this overload will leave you with backculled triangles. This can be nice if
    /// they're part of a model, but probably not if they're standalone in the world. Use
    /// [`Vertex::from_quad_with_backface()`] instead.
    ///
    /// # Arguments
    /// - `quad`: The [`rto::Quad`] to create the vertices from.
    ///
    /// # Returns
    /// - A set of four new Vertices; and
    /// - A set of six indices describing how to tie those vertices into two quads.
    #[inline]
    pub fn from_quad(quad: rto::Quad) -> ([Self; 4], [u16; 6]) {
        // Compute the four vertices
        let vs = [quad.pos, quad.pos + quad.u, quad.pos + quad.v, quad.pos + quad.u + quad.v];
        process_quad(vs)
    }

    /// Creates three vertices in one go from a [`rto::Quad`].
    ///
    /// Note that this overload generates _two_ quads on the same location, but with opposite
    /// clock orders to ensure that both sides are rendered when doing culling.
    ///
    /// # Arguments
    /// - `quad`: The [`rto::Quad`] to create the vertices from.
    ///
    /// # Returns
    /// - A set of four new Vertices; and
    /// - A set of twelve indices describing how to tie those vertices into two quads.
    #[inline]
    pub fn from_quad_with_backface(quad: rto::Quad) -> ([Self; 4], [u16; 12]) {
        // Create the triangle
        let (quad, [i0, i1, i2, i3, i4, i5]) = Self::from_quad(quad);
        (quad, [i0, i1, i2, i0, i2, i1, i3, i4, i5, i3, i5, i4])
    }
}

// Triangle
impl Vertex {
    /// Creates three vertices in one go from a [`rto::Triangle`].
    ///
    /// Note that this overload will leave you with backculled triangles. This can be nice if
    /// they're part of a model, but probably not if they're standalone in the world. Use
    /// [`Vertex::from_triangle_with_backface()`] instead.
    ///
    /// # Arguments
    /// - `triangle`: The [`rto::Triangle`] to create the vertices from.
    ///
    /// # Returns
    /// - A set of three new Vertices; and
    /// - A set of three indices describing how to tie those vertices into a triangle.
    #[inline]
    pub fn from_triangle(triangle: rto::Triangle) -> ([Self; 3], [u16; 3]) {
        // Compute the three positions
        let [pos0, pos1, pos2] =
            [vec3_as_f32_array(triangle.pos), vec3_as_f32_array(triangle.pos.add(triangle.u)), vec3_as_f32_array(triangle.pos.add(triangle.v))];
        // Compute the normal.
        // See: https://stackoverflow.com/a/6661242
        // For now, we will be cheap and just assume the face normal for all three vertices.
        let normal: [f32; 3] = vec3_as_f32_array(triangle.u.cross(triangle.v));

        // Now return the three vertices
        ([Self { pos: pos0, normal }, Self { pos: pos1, normal }, Self { pos: pos2, normal }], [0, 1, 2])
    }

    /// Creates three vertices in one go from a [`rto::Triangle`].
    ///
    /// Note that this overload generates _two_ triangles on the same location, but with opposite
    /// clock orders to ensure that both sides are rendered when doing culling.
    ///
    /// # Arguments
    /// - `triangle`: The [`rto::Triangle`] to create the vertices from.
    ///
    /// # Returns
    /// - A set of three new Vertices; and
    /// - A set of six indices describing how to tie those vertices into a triangle.
    #[inline]
    pub fn from_triangle_with_backface(triangle: rto::Triangle) -> ([Self; 3], [u16; 6]) {
        // Create the triangle
        let (triangle, [i0, i1, i2]) = Self::from_triangle(triangle);
        (triangle, [i0, i1, i2, i0, i2, i1])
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
            attributes:   &[wgpu::VertexAttribute { offset: 0, shader_location: 0, format: wgpu::VertexFormat::Float32x3 }, wgpu::VertexAttribute {
                offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                shader_location: 1,
                format: wgpu::VertexFormat::Float32x3,
            }],
        }
    }
}
