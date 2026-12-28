//  OBJECT.rs
//    by Lut99
//
//  Description:
//!   Defines a single, renderable object.
//

use std::collections::HashMap;
use std::fmt::Debug;

use log::{debug, warn};
use raytracer::specifications::{materials as rtm, objects as rto, transforms as rtt};

use super::material_list::MaterialList;
use super::vertex_list::VertexList;
use crate::spec::materials::{Diffuse, DiffuseLight};
use crate::spec::transforms::Transforms;


/***** HELPER FUNCTIONS *****/
/// Processes an object/material combination from the [`raytracer`].
fn process<O, M, M2>(
    orig: rto::Object<rto::DynObject, rtm::Material>,
    o: O,
    m: M2,
    t: Vec<rtt::Transform>,
    mats: &mut MaterialList<M>,
    list_getter: impl for<'a> FnOnce(&'a mut Object) -> &'a mut HashMap<usize, VertexList>,
) -> Option<Object>
where
    M: Debug + PartialEq + From<M2>,
    VertexList: From<O>,
{
    // Resolve the material in the diffuse list
    let m: M = m.into();
    let pos = mats.find_or_insert(m);

    // Add the object with this material reference
    let mut obj = Object::new();
    obj.orig = Some(orig);
    list_getter(&mut obj).insert(pos, VertexList::from(o));
    obj.transforms = Transforms::from_transforms(t);
    debug!(target: "World::from_scene_file", "Added a {}<{}> object (originally {})", std::any::type_name::<O>(), std::any::type_name::<M>(), std::any::type_name::<M2>());
    Some(obj)
}





/***** LIBRARY *****/
/// Defines a single, renderable object.
#[derive(Debug)]
pub struct Object {
    // Original
    /// The original `DynObject` to use for raytracing-debug purposes, if any.
    pub orig: Option<rto::Object<rto::DynObject, rtm::Material>>,

    // Mesh
    /// The list of vertices with diffuse material for this object.
    ///
    /// Every entry corresponds to an entry in the diffuse material list.
    pub vs_diffuse: HashMap<usize, VertexList>,
    /// The list of vertices with diffuse lighting material for this object.
    ///
    /// Every entry corresponds to an entry in the diffuse material list.
    pub vs_diffuse_light: HashMap<usize, VertexList>,

    // Transforms
    /// All of the transforms.
    pub transforms: Transforms,
}

// Constructors
impl Object {
    /// Creates a new, empty object.
    #[inline(always)]
    pub fn new() -> Self { Self { orig: None, vs_diffuse: HashMap::new(), vs_diffuse_light: HashMap::new(), transforms: Transforms::new() } }

    /// Creates an object around a [raytracer] object.
    ///
    /// # Arguments
    /// - `diffuse`: A [`MaterialList`] to update with any new diffuse instances we encounter.
    /// - `diffuse_light`: A [`MaterialList`] to update with any new diffuse lights we encounter.
    /// - `obj`: The [`JsonObject`](rto::JsonObject) to process.
    ///
    /// # Returns
    /// A new Object if we could process it, or [`None`] if we didn't know (yet) what to do with the `obj`.
    #[track_caller]
    pub fn from_obj(diffuse: &mut MaterialList<Diffuse>, diffuse_light: &mut MaterialList<DiffuseLight>, obj: rto::JsonObject) -> Option<Self> {
        match obj {
            rto::JsonObject::Group(group) => {
                warn!(target: "World::from_scene_file", "Encountered unsupported group {group:?}");
                None
            },

            rto::JsonObject::Object(obj) => {
                let orig = obj.clone();
                let rto::Object { obj, mat, transforms, volumized: _ } = obj;
                match (obj, mat, transforms) {
                    // Diffuse
                    (rto::DynObject::Box(o), rtm::Material::Diffuse(m), t) => process(orig, o, m, t, diffuse, |o| &mut o.vs_diffuse),
                    (rto::DynObject::Box(o), rtm::Material::Lambertian(m), t) => process(orig, o, m, t, diffuse, |o| &mut o.vs_diffuse),
                    (rto::DynObject::Quad(o), rtm::Material::Diffuse(m), t) => process(orig, o, m, t, diffuse, |o| &mut o.vs_diffuse),
                    (rto::DynObject::Quad(o), rtm::Material::Lambertian(m), t) => process(orig, o, m, t, diffuse, |o| &mut o.vs_diffuse),
                    (rto::DynObject::Triangle(o), rtm::Material::Diffuse(m), t) => process(orig, o, m, t, diffuse, |o| &mut o.vs_diffuse),
                    (rto::DynObject::Triangle(o), rtm::Material::Lambertian(m), t) => process(orig, o, m, t, diffuse, |o| &mut o.vs_diffuse),

                    // Diffuse light
                    (rto::DynObject::Box(o), rtm::Material::DiffuseLight(m), t) => process(orig, o, m, t, diffuse_light, |o| &mut o.vs_diffuse_light),
                    (rto::DynObject::Quad(o), rtm::Material::DiffuseLight(m), t) => {
                        process(orig, o, m, t, diffuse_light, |o| &mut o.vs_diffuse_light)
                    },
                    (rto::DynObject::Triangle(o), rtm::Material::DiffuseLight(m), t) => {
                        process(orig, o, m, t, diffuse_light, |o| &mut o.vs_diffuse_light)
                    },

                    // Unrecognized
                    (o, m, _) => {
                        warn!(target: "World::from_scene_file", "Encountered unsupported object/material combination {o:?}/{m:?}");
                        None
                    },
                }
            },

            #[cfg(feature = "obj")]
            rto::JsonObject::Model(_) => panic!("Please load all external files first"),
        }
    }
}

// GPU
impl Object {
    /// Loads the vertex buffer's resources, internally.
    pub fn load_gpu(&mut self, device: &wgpu::Device, trans_bind_group_layout: &wgpu::BindGroupLayout) {
        for (i, vs) in self.vs_diffuse.values_mut().enumerate() {
            vs.load_gpu(&format!("diffuse vertex buffer {i}"), device);
        }
        for (i, vs) in self.vs_diffuse_light.values_mut().enumerate() {
            vs.load_gpu(&format!("diffuse light vertex buffer {i}"), device);
        }
        self.transforms.load_gpu(device, trans_bind_group_layout);
    }

    /// Records this object's resources on the given pass.
    ///
    /// # Arguments
    /// - `offset`: The bind group offset for the  transform matrix.
    /// - `mat_i`: The index of the material which we're rendering.
    ///
    /// # Returns
    /// The number of vertices (as index count) attached.
    #[track_caller]
    pub fn record_diffuse_on(&self, offset: u32, mat_i: usize, pass: &mut wgpu::RenderPass<'_>) -> u32 {
        let Some(vs) = self.vs_diffuse.get(&mat_i) else { return 0 };

        // Attach the transform matrix
        self.transforms.record_on(offset, pass);
        // Attach the vertices & indices
        vs.record_on(pass);

        // Return how many were attached
        vs.len()
    }

    /// Records this object's resources on the given pass.
    ///
    /// # Arguments
    /// - `offset`: The bind group offset for the  transform matrix.
    /// - `mat_i`: The index of the material which we're rendering.
    ///
    /// # Returns
    /// The number of vertices (as index count) attached.
    #[track_caller]
    pub fn record_diffuse_light_on(&self, offset: u32, mat_i: usize, pass: &mut wgpu::RenderPass<'_>) -> u32 {
        let Some(vs) = self.vs_diffuse_light.get(&mat_i) else { return 0 };

        // Attach the transform matrix
        self.transforms.record_on(offset, pass);
        // Attach the vertices & indices
        vs.record_on(pass);

        // Return how many were attached
        vs.len()
    }
}
