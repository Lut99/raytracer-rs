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
pub use light_list::LightList;
use log::debug;
pub use material_list::MaterialList;
use object::Object;
use raytracer::specifications::scene::SceneFile;
pub use vertex_list::VertexList;

use crate::spec::materials::{Diffuse, DiffuseLight};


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
        let mut diffuse = MaterialList::new();
        let mut diffuse_light = MaterialList::new();
        let objs: Vec<Object> = scene.objects.into_iter().filter_map(|obj| Object::from_obj(&mut diffuse, &mut diffuse_light, obj)).collect();
        println!("{diffuse:?}");
        println!("{diffuse_light:?}");
        println!(
            "{:?}",
            objs.iter()
                .flat_map(|o| o
                    .vs_diffuse
                    .keys()
                    .map(|k| format!("Diffuse {k}"))
                    .chain(o.vs_diffuse_light.keys().map(|k| format!("DiffuseLight {k}"))))
                .collect::<Vec<String>>()
        );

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
