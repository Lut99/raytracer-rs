//  WORLD.rs
//    by Lut99
//
//  Description:
//!   An equivalent to [`raytracer`]'s [`HitList`](raytracer::hitlist::HitList)
//!   but for the rasterizer and, therefor, quite different.
//

// Modules
mod light_list;
mod material_list;
pub mod object;
mod vertex_list;

// Imports & Exports
use std::fmt::Debug;

pub use light_list::LightList;
use log::{debug, warn};
pub use material_list::MaterialList;
use object::Object;
use raytracer::specifications::scene::SceneFile;
use raytracer::specifications::{materials as rtm, objects as rto, transforms as rtt};
pub use vertex_list::VertexList;

use crate::spec::materials::{Diffuse, DiffuseLight};
use crate::spec::transforms::Transforms;


/***** HELPER FUNCTIONS *****/
/// Processes something 'diffuse'.
fn process_diffuse<O, M, M2>(o: O, m: M2, t: Vec<rtt::Transform>, objs: &mut Vec<Object>, mats: &mut MaterialList<M>)
where
    M: Debug + PartialEq + From<M2>,
    VertexList: From<O>,
{
    // Resolve the material in the diffuse list
    let m: M = m.into();
    let pos = mats.find_or_insert(m);

    // Add the object with this material reference
    let mut obj = Object::new();
    obj.vs_diffuse.insert(pos, VertexList::from(o));
    obj.transforms = Transforms::from_transforms(t);
    objs.push(obj);
    debug!(target: "World::from_scene_file", "Added a {}<{}> object (originally {})", std::any::type_name::<O>(), std::any::type_name::<M>(), std::any::type_name::<M2>())
}

/// Processes something 'diffuse_light'.
fn process_diffuse_light<O, M, M2>(o: O, m: M2, t: Vec<rtt::Transform>, objs: &mut Vec<Object>, mats: &mut MaterialList<M>)
where
    M: Debug + PartialEq + From<M2>,
    VertexList: From<O>,
{
    // Resolve the material in the diffuse list
    let m: M = m.into();
    let pos = mats.find_or_insert(m);

    // Add the object with this material reference
    let mut obj = Object::new();
    obj.vs_diffuse_light.insert(pos, VertexList::from(o));
    obj.transforms = Transforms::from_transforms(t);
    objs.push(obj);
    debug!(target: "World::from_scene_file", "Added a {}<{}> object (originally {})", std::any::type_name::<O>(), std::any::type_name::<M>(), std::any::type_name::<M2>())
}





/***** LIBRARY *****/
/// A collection of everything renderable in a scene.
pub struct World {
    /// All of the lights in the scene.
    pub lights: LightList,
    /// All of the objects to render.
    pub objs: Vec<Object>,
    /// All of the diffuse materials used in this scene.
    pub diffuse: MaterialList<Diffuse>,
    /// All of the diffuse lighting materials used in this scene.
    pub diffuse_light: MaterialList<DiffuseLight>,
}

// Constructors
impl World {
    /// Constructor for the World that initializes it as empty.
    #[inline(always)]
    pub const fn new() -> Self {
        Self { lights: LightList::new(), objs: Vec::new(), diffuse: MaterialList::new(), diffuse_light: MaterialList::new() }
    }

    /// Constructor for the World that initializes it from a raytracer scene file.
    ///
    /// # Arguments
    /// - `scene`: A [`SceneFile`] file to load.
    ///
    /// # Returns
    /// A new World with the objects in the `scene` loaded in it.
    #[track_caller]
    pub fn from_scene_file(scene: SceneFile) -> Self {
        // Go through objects
        debug!(target: "World::new", "Loading scene objects...");
        let mut objs = Vec::new();
        let mut diffuse = MaterialList::new();
        let mut diffuse_light = MaterialList::new();
        for obj in scene.objects {
            // Inspect what's going on here
            match obj {
                rto::JsonObject::Group(group) => {
                    warn!(target: "World::from_scene_file", "Encountered unsupported group {group:?}")
                },

                rto::JsonObject::Object(obj) => match (obj.obj, obj.mat) {
                    // Diffuse
                    (rto::DynObject::Box(o), rtm::Material::Diffuse(m)) => process_diffuse(o, m, obj.transforms, &mut objs, &mut diffuse),
                    (rto::DynObject::Box(o), rtm::Material::Lambertian(m)) => process_diffuse(o, m, obj.transforms, &mut objs, &mut diffuse),
                    (rto::DynObject::Quad(o), rtm::Material::Diffuse(m)) => process_diffuse(o, m, obj.transforms, &mut objs, &mut diffuse),
                    (rto::DynObject::Quad(o), rtm::Material::Lambertian(m)) => process_diffuse(o, m, obj.transforms, &mut objs, &mut diffuse),
                    (rto::DynObject::Triangle(o), rtm::Material::Diffuse(m)) => process_diffuse(o, m, obj.transforms, &mut objs, &mut diffuse),
                    (rto::DynObject::Triangle(o), rtm::Material::Lambertian(m)) => process_diffuse(o, m, obj.transforms, &mut objs, &mut diffuse),

                    // Diffuse light
                    (rto::DynObject::Box(o), rtm::Material::DiffuseLight(m)) => {
                        process_diffuse_light(o, m, obj.transforms, &mut objs, &mut diffuse_light)
                    },
                    (rto::DynObject::Quad(o), rtm::Material::DiffuseLight(m)) => {
                        process_diffuse_light(o, m, obj.transforms, &mut objs, &mut diffuse_light)
                    },
                    (rto::DynObject::Triangle(o), rtm::Material::DiffuseLight(m)) => {
                        process_diffuse_light(o, m, obj.transforms, &mut objs, &mut diffuse_light)
                    },

                    // Unrecognized
                    (o, m) => warn!(target: "World::from_scene_file", "Encountered unsupported object/material combination {o:?}/{m:?}"),
                },

                #[cfg(feature = "obj")]
                rto::JsonObject::Model(_) => panic!("Please load all external files first"),
            }
        }

        // Create the lights list from the list of objects
        let lights = LightList::from_objs(DiffuseLight::from(scene.environment.background), &diffuse_light, &objs);

        // Done, create self
        Self { lights, objs, diffuse, diffuse_light }
    }
}

// GPU
impl World {
    /// Loads the required GPU resources.
    pub fn load_gpu(
        &mut self,
        device: &wgpu::Device,
        light_bind_group_layout: &wgpu::BindGroupLayout,
        trans_bind_group_layout: &wgpu::BindGroupLayout,
        diffuse_mat_bind_group_layout: Option<&wgpu::BindGroupLayout>,
        diffuse_light_mat_bind_group_layout: Option<&wgpu::BindGroupLayout>,
    ) {
        // Load the lights & objects
        self.lights.load_gpu(device, &light_bind_group_layout);
        for obj in &mut self.objs {
            obj.load_gpu(device, &trans_bind_group_layout);
        }

        // Load the pipeline(s) and material(s)
        self.diffuse.load_gpu(device, diffuse_mat_bind_group_layout);
        self.diffuse_light.load_gpu(device, diffuse_light_mat_bind_group_layout);
    }
}
