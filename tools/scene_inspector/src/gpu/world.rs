//  WORLD.rs
//    by Lut99
//
//  Description:
//!   An equivalent to [`raytracer`]'s [`HitList`](raytracer::hitlist::HitList)
//!   but for the rasterizer and, therefor, quite different.
//

use log::warn;
use raytracer::math::aabb::Interval;
use raytracer::specifications::scene::SceneFile;
use raytracer::specifications::{materials as rtm, objects as rto};

use crate::gpu::Pipeline;
use crate::math::Camera;
use crate::spec::Renderer;
use crate::spec::triangle_diffuse::TriangleDiffuseRenderer;


/***** AUXILLARY *****/
/// Defines a

/***** LIBRARY *****/
/// A collection of everything renderable in a scene.
pub struct World {
    // Misc
    /// Information about the camera in the World.
    pub cam: Camera,

    // Objects
    /// A list of vertices with the diffuse material.
    pub triangles_diffuse: (TriangleDiffuseRenderer, Option<Pipeline>),
}

// Constructors
impl World {
    /// Constructor for the World that initializes it as empty.
    #[inline(always)]
    pub const fn new(cam: Camera) -> Self { Self { cam, triangles_diffuse: (TriangleDiffuseRenderer::new(), None) } }

    /// Constructor for the World that initializes it from a raytracer scene file.
    ///
    /// # Arguments
    /// - `scene`: A [`SceneFile`] file to load.
    ///
    /// # Returns
    /// A new World with the objects in the `scene` loaded in it.
    pub fn from_scene_file(scene: SceneFile) -> Self {
        // Get the camera settings
        let cam = Camera::new(
            scene.camera.vfov,
            u32::from(scene.camera.dims.1) as f64 / u32::from(scene.camera.dims.0) as f64,
            Interval::new(0.1, 100.0),
            scene.camera.pos.lookfrom,
            scene.camera.pos.lookat,
            scene.camera.pos.lookup,
        );

        // Decompress the json objects
        let mut objs = Vec::new();
        rto::JsonObject::decompress(scene.objects, &mut objs);

        // Go through objects
        let mut triangle_diffuse = TriangleDiffuseRenderer::new();
        for obj in objs {
            // Push the objects
            match (obj.obj, obj.mat) {
                (rto::DynObject::Triangle(o), rtm::Material::Diffuse(m)) => {
                    triangle_diffuse.push_triangle_diffuse(o, m);
                },
                (rto::DynObject::Triangle(o), rtm::Material::Lambertian(m)) => {
                    triangle_diffuse.push_triangle_lambertian(o, m);
                },
                (rto::DynObject::Quad(o), rtm::Material::Diffuse(m)) => {
                    triangle_diffuse.push_quad_diffuse(o, m);
                },
                (rto::DynObject::Quad(o), rtm::Material::Lambertian(m)) => {
                    triangle_diffuse.push_quad_lambertian(o, m);
                },

                (o, m) => warn!(target: "World::from_scene_file", "Encountered unsupported object/material combination {o:?}/{m:?}"),
            };
        }

        // Done, create self
        Self { cam, triangles_diffuse: (triangle_diffuse, None) }
    }
}

// GPU
impl World {
    /// Loads the required GPU resources.
    pub fn load_gpu(&mut self, device: &wgpu::Device, surface_format: wgpu::TextureFormat, cam_bind_group_layout: &wgpu::BindGroupLayout) {
        // Load the camera
        self.cam.load_gpu(device);

        // Create/update the pipeline structures
        match &mut self.triangles_diffuse.1 {
            Some(pipeline) => self.triangles_diffuse.0.update_pipeline(device, surface_format, cam_bind_group_layout, pipeline),
            None => self.triangles_diffuse.1 = Some(self.triangles_diffuse.0.create_pipeline(device, surface_format, cam_bind_group_layout)),
        }
    }

    /// Writes all pipelines' draw calls to a render pass.
    ///
    /// # Arguments
    /// - `pass`: The [`wgpu::RenderPass`] to write to.
    #[track_caller]
    pub fn record_on(&self, pass: &mut wgpu::RenderPass) {
        let Some(triangle_diffuse) = &self.triangles_diffuse.1 else { panic!("Cannot call World::record_on() before calling World::load_gpu()!") };

        triangle_diffuse.record_on(&self.cam, pass);
    }
}
