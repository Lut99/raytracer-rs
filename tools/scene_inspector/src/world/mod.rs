//  WORLD.rs
//    by Lut99
//
//  Description:
//!   An equivalent to [`raytracer`]'s [`HitList`](raytracer::hitlist::HitList)
//!   but for the rasterizer and, therefor, quite different.
//

// Modules
pub mod object;

// Imports
use log::{debug, warn};
use math::Interval;
use object::Object;
use raytracer::specifications::scene::SceneFile;
use raytracer::specifications::{materials as rtm, objects as rto};

use crate::gpu::renderers::{AxisRenderer, VertexRenderer};
use crate::gpu::vertex_list::VertexList;
use crate::math::Camera;
use crate::spec::materials::{Diffuse, LoadedMaterial, Material as _};
use crate::spec::transforms::Transforms;


/***** HELPER FUNCTIONS *****/
/// Returns an existing pos OR adds the material and returns a new one.
fn find_or_insert_mat<M: PartialEq>(mat: M, vec: &mut Vec<(M, Option<LoadedMaterial>)>) -> usize {
    let mut pos: Option<usize> = None;
    for (i, (d, _)) in vec.iter().enumerate() {
        if &mat == d {
            pos = Some(i);
            break;
        }
    }
    pos.unwrap_or_else(|| {
        vec.push((mat, None));
        vec.len() - 1
    })
}

/// Processes something 'diffuse'.
fn process<O, M, M2>(o: O, m: M2, objs: &mut Vec<Object>, mats: &mut Vec<(M, Option<LoadedMaterial>)>)
where
    M: PartialEq + From<M2>,
    VertexList: From<O>,
{
    // Resolve the material in the diffuse list
    let m: M = m.into();
    let pos = find_or_insert_mat(m, mats);

    // Add the object with this material reference
    let mut obj = Object::new();
    obj.vs_diffuse.insert(pos, VertexList::from(o));
    objs.push(obj);
    debug!(target: "World::from_scene_file", "Added a {}<{}> object (originally {})", std::any::type_name::<O>(), std::any::type_name::<M>(), std::any::type_name::<M2>())
}





/***** LIBRARY *****/
/// A collection of everything renderable in a scene.
pub struct World {
    // Misc
    /// Information about the camera in the World.
    pub cam:  Camera,
    /// The axis renderer.
    pub axes: Option<AxisRenderer>,

    // Objects & Materials
    /// All of the objects to render.
    pub objs:    Vec<Object>,
    /// All of the diffuse materials used in this scene.
    pub diffuse: (Vec<(Diffuse, Option<LoadedMaterial>)>, Option<VertexRenderer<Diffuse>>),
}

// Constructors
impl World {
    /// Constructor for the World that initializes it as empty.
    #[inline(always)]
    pub const fn new(cam: Camera) -> Self { Self { cam, axes: None, objs: Vec::new(), diffuse: (Vec::new(), None) } }

    /// Constructor for the World that initializes it from a raytracer scene file.
    ///
    /// # Arguments
    /// - `scene`: A [`SceneFile`] file to load.
    ///
    /// # Returns
    /// A new World with the objects in the `scene` loaded in it.
    #[track_caller]
    pub fn from_scene_file(scene: SceneFile) -> Self {
        // Get the camera settings
        debug!(target: "World::new", "Creating new Camera...");
        let cam = Camera::new(
            (u32::from(scene.camera.dims.0), u32::from(scene.camera.dims.1)),
            scene.camera.vfov,
            Interval::new(0.1, 100.0),
            // scene.camera.pos.lookfrom,
            // scene.camera.pos.lookat,
            // scene.camera.pos.lookup,
            math::Vec3::new(300.0, 0.0, 0.0),
            math::Vec3::new(0.0, 0.0, 0.0),
            math::Vec3::new(0.0, 1.0, 0.0),
        );

        // Go through objects
        debug!(target: "World::new", "Loading scene objects...");
        let mut objs = Vec::new();
        let mut diffuse = Vec::new();
        for obj in scene.objects {
            // Inspect what's going on here
            match obj {
                rto::JsonObject::Group(g) => {
                    warn!(target: "World::from_scene_file", "Encountered unsupported group {g:?}")
                },

                rto::JsonObject::Object(o) => match (o.obj, o.mat) {
                    // Diffuse
                    (rto::DynObject::Box(o), rtm::Material::Diffuse(m)) => process(o, m, &mut objs, &mut diffuse),
                    (rto::DynObject::Box(o), rtm::Material::Lambertian(m)) => process(o, m, &mut objs, &mut diffuse),
                    (rto::DynObject::Quad(o), rtm::Material::Diffuse(m)) => process(o, m, &mut objs, &mut diffuse),
                    (rto::DynObject::Quad(o), rtm::Material::Lambertian(m)) => process(o, m, &mut objs, &mut diffuse),
                    (rto::DynObject::Triangle(o), rtm::Material::Diffuse(m)) => process(o, m, &mut objs, &mut diffuse),
                    (rto::DynObject::Triangle(o), rtm::Material::Lambertian(m)) => process(o, m, &mut objs, &mut diffuse),

                    // Unrecognized
                    (o, m) => warn!(target: "World::from_scene_file", "Encountered unsupported object/material combination {o:?}/{m:?}"),
                },

                #[cfg(feature = "obj")]
                rto::JsonObject::Model(_) => panic!("Please load all external files first"),
            }
        }

        // Done, create self
        Self { cam, axes: None, objs, diffuse: (diffuse, None) }
    }
}

// GPU
impl World {
    /// Loads the required GPU resources.
    pub fn load_gpu(&mut self, device: &wgpu::Device, surface_format: wgpu::TextureFormat) {
        // Load the camera & transitions bind group layout
        self.cam.load_gpu(device);
        let trans_bind_group_layout = device.create_bind_group_layout(&Transforms::BIND_GROUP_LAYOUT_DESCRIPTOR);

        // Load the axis renderer.
        self.axes = Some(AxisRenderer::new(device, surface_format, self.cam.bind_group_layout()));

        // Load the objects
        for obj in &mut self.objs {
            obj.load_gpu(device, &trans_bind_group_layout);
        }

        // Load the pipeline(s) and material(s)
        self.diffuse.1 = Some(VertexRenderer::<Diffuse>::new(device, surface_format, self.cam.bind_group_layout(), &trans_bind_group_layout));
        for (mat, loaded_mat) in &mut self.diffuse.0 {
            *loaded_mat = Some(mat.load_gpu(device, self.diffuse.1.as_ref().unwrap().mat_bind_group_layout()));
        }
    }

    /// Writes all pipelines' draw calls to a render pass.
    ///
    /// # Arguments
    /// - `pass`: The [`wgpu::RenderPass`] to write to.
    #[track_caller]
    pub fn record_on(&self, pass: &mut wgpu::RenderPass) {
        let (Some(axes), Some(diffuse)) = (&self.axes, &self.diffuse.1) else { panic!("Call World::load_gpu() before calling World::record_on()") };

        // Set the camera always at the start
        pass.set_bind_group(0, self.cam.bind_group(), &[]);

        // Render the axes
        axes.record_on(pass);

        // Do all materials
        let mut rec = diffuse.start_record_on(pass);
        for (i, (_, loaded_mat)) in self.diffuse.0.iter().enumerate() {
            let Some(loaded_mat) = loaded_mat else { panic!("Call World::load_gpu() before calling World::record_on()") };
            let mut rec = rec.record_mat(loaded_mat);
            for obj in &self.objs {
                // Record the object's resources
                let mut rec = rec.record_obj(obj);

                // Only do vertices for this material _instance_, not just its type
                let Some(vs) = obj.vs_diffuse.get(&i) else { continue };
                rec.record_draw(vs);
            }
        }
    }
}
