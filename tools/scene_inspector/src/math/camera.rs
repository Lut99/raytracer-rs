//  CAMERA.rs
//    by Lut99
//
//  Description:
//!   A total copy of [`raytracer::math::Camera`] but now for rasterization
//!   instead or rays ¯\_(ツ)_/¯
//

use log::debug;
use raytracer::specifications::scene::SceneFile;
use wgpu::util::DeviceExt;

use super::{Deg, Interval, Mat4, Projection, Vec3, Vec4};


/***** CONSTANTS *****/
/// The default matrix we use to go from OpenGL's coordinate system to WGPU's coordinate system
pub const OPENGL_TO_WGPU: Mat4 =
    Mat4::new(Vec4::new(1.0, 0.0, 0.0, 0.0), Vec4::new(0.0, 1.0, 0.0, 0.0), Vec4::new(0.0, 0.0, 0.5, 0.5), Vec4::new(0.0, 0.0, 0.0, 1.0));





/***** LIBRARY *****/
/// Represents a [`raytracer::math::Camera`] but for rasterization.
pub struct Camera {
    /// The projection takes care of projections.
    pub proj:     Projection,
    /// The point where the camera is.
    pub lookfrom: Vec3,
    /// The point where the camera looks at.
    pub lookat:   Vec3,
    /// A vector pointing to the up of the camera.
    pub lookup:   Vec3,

    // GPU
    /// A buffer to load the raw CPU data in.
    gpu: Option<(wgpu::Buffer, wgpu::BindGroupLayout, wgpu::BindGroup)>,
}

// Constructors
impl Camera {
    /// Creates a new Camera based on the given position vectors.
    ///
    /// # Arguments
    /// - `dims`: The dimensions of the camera's viewport.
    /// - `vfov`: The vertical Field-of-View for the camera, in degrees.
    /// - `z`: Determines what on the Z-axis is rendered, and what is trimmed.
    /// - `lookfrom`: The point where the camera is.
    /// - `lookat`: The point where the camera looks at.
    /// - `lookup`: A vector pointing to the up of the camera.
    ///
    /// # Returns
    /// A new Camera.
    #[inline]
    pub fn new(dims: (u32, u32), vfov: impl Into<Deg>, z: Interval, lookfrom: Vec3, lookat: Vec3, lookup: Vec3) -> Self {
        Self { proj: Projection::new(dims, vfov.into(), z), lookfrom, lookat, lookup, gpu: None }
    }

    /// Constructor for the World that initializes it from a raytracer scene file.
    ///
    /// # Arguments
    /// - `scene`: A [`SceneFile`] file to load.
    ///
    /// # Returns
    /// A new World with the objects in the `scene` loaded in it.
    #[track_caller]
    pub fn from_scene_file(scene: &SceneFile) -> Self {
        // Get the camera settings
        debug!(target: "Camera::from_scene_file", "Creating new Camera...");
        Self::new(
            (u32::from(scene.camera.dims.0), u32::from(scene.camera.dims.1)),
            scene.camera.vfov,
            Interval::new(0.1, 100000.0),
            scene.camera.pos.lookfrom,
            scene.camera.pos.lookat,
            scene.camera.pos.lookup,
        )
    }
}

// Camera
impl Camera {
    /// Builds a view-projection matrix that implemens the full camera.
    ///
    /// Essentially combines [`Projection::mat4()`] and [`Camera::mat4()`].
    ///
    /// # Returns
    /// A 4D matrix that represents the current cammera.
    pub fn view_proj_mat4(&self) -> Mat4 { self.proj.mat4().matmul(self.mat4()) }

    /// Builds a view matrix that moves & rotates the entire scene in accordance with the camera's
    /// position.
    ///
    /// # Returns
    /// A 4D matrix that represents the current camera's position & orientation.
    pub fn mat4(&self) -> Mat4 { Mat4::view(self.lookfrom, self.lookat, self.lookup) }
}

// GPU
impl Camera {
    /// Internal helper for getting a WGPU-friendly matrix.
    fn _build_view_proj_mat4(&self) -> [[f32; 4]; 4] {
        // NOTE: We do this transposed because our matrix representation is transposed from what
        // WGPU expects.
        OPENGL_TO_WGPU.matmul(self.view_proj_mat4()).transpose().as_f32()
    }

    /// Loads GPU resources for this camera's matrix.
    ///
    /// The resources are loaded as a uniform buffer, with bind group layouts.
    ///
    /// # Arguments
    /// - `device`: The [`wgpu::Device`] to load on.
    pub fn load_gpu(&mut self, device: &wgpu::Device) {
        // Build the view projection matrix
        let view_proj = self._build_view_proj_mat4();

        // Create the buffer
        let buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label:    Some("camera buffer"),
            contents: bytemuck::cast_slice(std::slice::from_ref(&view_proj)),
            usage:    wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }],
            label:   Some("camera bind group layout"),
        });
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout:  &bgl,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() }],
            label:   Some("camera bind group"),
        });

        // Store self
        self.gpu = Some((buf, bgl, bg));
    }

    /// Updates the GPU resources for this camera's values.
    ///
    /// The resources are loaded as a uniform buffer, with bind group layouts.
    ///
    /// # Arguments
    /// - `queue`: The [`wgpu::Queue`] to update the uniform buffer with.
    pub fn sync_gpu(&mut self, queue: &wgpu::Queue) {
        let Some((buf, _, _)) = &self.gpu else { panic!("Cannot call Camera::sync_gpu() before calling Camera::load_gpu()") };

        // Build the view projection matrix & update the buffer with it
        let view_proj = self._build_view_proj_mat4();
        queue.write_buffer(buf, 0, bytemuck::cast_slice(std::slice::from_ref(&view_proj)));
    }



    /// Returns the inner bind group layout.
    ///
    /// # Panics
    /// This function panics if you haven't yet called [`Camera::load_gpu()`].
    #[inline]
    #[track_caller]
    pub const fn bind_group_layout(&self) -> &wgpu::BindGroupLayout {
        let Some((_, bgl, _)) = &self.gpu else { panic!("Cannot call Camera::bind_group_layout() before calling Camera::load_gpu()") };
        bgl
    }

    /// Returns the inner bind group.
    ///
    /// # Panics
    /// This function panics if you haven't yet called [`Camera::load_gpu()`].
    #[inline]
    #[track_caller]
    pub const fn bind_group(&self) -> &wgpu::BindGroup {
        let Some((_, _, bg)) = &self.gpu else { panic!("Cannot call Camera::bind_group() before calling Camera::load_gpu()") };
        bg
    }
}
