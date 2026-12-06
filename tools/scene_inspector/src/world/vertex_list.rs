//  VERTEX LIST.rs
//    by Lut99
//
//  Description:
//!   Contributes the [`VertexList`].
//

use raytracer::specifications::objects as rto;
use wgpu::util::DeviceExt as _;

use crate::gpu::vertex::Vertex;


/***** LIBRARY *****/
/// Defines a list of [`Vertex`]es.
#[derive(Debug)]
pub struct VertexList {
    /// The list of vertices in this buffer.
    pub vs: Vec<Vertex>,
    /// The list of indices in this buffer.
    pub is: Vec<u16>,
    /// The associated GPU resources.
    gpu:    Option<(wgpu::Buffer, wgpu::Buffer)>,
}

// Constructors
impl VertexList {
    /// Constructs a new VertexList without any vertices in it.
    #[inline(always)]
    pub const fn new() -> Self { Self { vs: Vec::new(), is: Vec::new(), gpu: None } }

    /// Constructs a new VertexList without any vertices in it, but with space allocated for
    /// some.
    ///
    /// # Arguments
    /// - `vcapacity`: The _minimum_ number of vertices which can be added to this buffer after
    ///   creation before it has to be deallocated. See [`Vec::with_capacity()`] for more
    ///   information.
    /// - `icapacity`: The _minimum_ number of indices which can be added to this buffer after
    ///   creation before it has to be deallocated. See [`Vec::with_capacity()`] for more
    ///   information.
    pub fn with_capacity(vcapacity: usize, icapacity: usize) -> Self {
        Self { vs: Vec::with_capacity(vcapacity), is: Vec::with_capacity(icapacity), gpu: None }
    }

    /// Constructs a new VertexList with the given vertices & indices.
    ///
    /// # Arguments
    /// - `vs`: The list of vertices to add.
    /// - `is`: The list of indices to add.
    #[inline(always)]
    pub const fn with_data(vs: Vec<Vertex>, is: Vec<u16>) -> Self { Self { vs, is, gpu: None } }
}

// Collection
impl VertexList {
    /// Computes the average vertex out of all of them.
    pub fn compute_average_point(&self) -> [f32; 3] {
        let mut point = [0.0, 0.0, 0.0];
        for v in &self.vs {
            point[0] += v.pos[0];
            point[1] += v.pos[1];
            point[2] += v.pos[2];
        }
        point[0] /= self.vs.len() as f32;
        point[1] /= self.vs.len() as f32;
        point[2] /= self.vs.len() as f32;
        point
    }



    /// Returns the number of _indices_ in this list; i.e., how many vertices would be "seen"
    /// eventually.
    #[inline(always)]
    pub const fn len(&self) -> u32 { self.is.len() as u32 }
}

// GPU
impl VertexList {
    /// Loads the currently stored vertices on the GPU.
    ///
    /// # Arguments
    /// - `label`: A label detailling where we create the vertices & indices for.
    /// - `device`: The [`wgpu::Device`] to load on.
    pub fn load_gpu(&mut self, label: &str, device: &wgpu::Device) {
        self.gpu = Some((
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label:    Some(&format!("{label} vertex buffer")),
                contents: bytemuck::cast_slice(&self.vs),
                usage:    wgpu::BufferUsages::VERTEX,
            }),
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label:    Some(&format!("{label} index buffer")),
                contents: bytemuck::cast_slice(&self.is),
                usage:    wgpu::BufferUsages::INDEX,
            }),
        ))
    }

    /// Writes the internal vertex- and index buffers to the given pass.
    ///
    /// # Arguments
    /// - `pass`: A [`wgpu::RenderPass`] to attach to.
    #[track_caller]
    pub fn record_on(&self, pass: &mut wgpu::RenderPass) {
        let Some((vbuf, ibuf)) = &self.gpu else { panic!("Call `VertexList::load_gpu()` before calling `VertexList::record_on()`.") };

        // Attach the vertex & index buffers
        pass.set_vertex_buffer(0, vbuf.slice(..));
        pass.set_index_buffer(ibuf.slice(..), wgpu::IndexFormat::Uint16);
    }
}

// Compatability
impl From<rto::Box> for VertexList {
    fn from(value: rto::Box) -> Self {
        let (vs, is) = Vertex::from_box(value);
        Self::with_data(vs.to_vec(), is.to_vec())
    }
}
impl From<rto::Quad> for VertexList {
    fn from(value: rto::Quad) -> Self {
        let (vs, is) = Vertex::from_quad_with_backface(value);
        Self::with_data(vs.to_vec(), is.to_vec())
    }
}
impl From<rto::Triangle> for VertexList {
    fn from(value: rto::Triangle) -> Self {
        let (vs, is) = Vertex::from_triangle_with_backface(value);
        Self::with_data(vs.to_vec(), is.to_vec())
    }
}
