//  RAYCASTER.rs
//    by Lut99
//
//  Description:
//!   Handles logic around casting rays (lol) for checking what object a mouse
//!   hovers over.
//

use raytracer::math::Ray;
use raytracer::specifications::scene::{Background, Environment};

use crate::math::{Camera, Vec3};
use crate::world::World;


/***** LIBRARY *****/
pub struct Raycaster {}

// Constructors
impl Raycaster {
    /// Constructor for the Raycaster.
    #[inline(always)]
    pub const fn new() -> Self { Self {} }
}

// Raycaster
impl Raycaster {
    /// Given an X/Y screen coordinate, the current [`Camera`] and a [`World`] of objects, returns
    /// if any is hovered over by the mouse.
    ///
    /// # Arguments
    /// - `pos`: An X/Y screen coordinate where the mouse is currently at.
    /// - `cam`: A [`Camera`] describing where the screen is in world space.
    /// - `world`: A list of objects to potentially hit.
    ///
    /// # Returns
    /// The index of a hit object, or else [`None`] if none were hit.
    #[inline(always)]
    pub fn hittest(&self, pos: (f64, f64), cam: &Camera, world: &World) -> Option<usize> {
        // Compute the rectangle of the camera's position
        let dist = (cam.lookfrom - cam.lookat).unit();
        let u = cam.lookup.cross(dist).unit();
        let v = dist.cross(u);
        let horizontal: Vec3 = cam.proj.dims.0 as f64 * u; // Right to left
        let vertical: Vec3 = cam.proj.dims.1 as f64 * v; // Top to bottom
        let lower_left: Vec3 = cam.lookfrom + horizontal / 2.0 - vertical / 2.0;
        println!("dims {:?}", cam.proj.dims);
        println!("lower_left {lower_left:?}");
        println!("horizontal {horizontal:?}");
        println!("vertical {vertical:?}");

        // Turn that with the mouse position into a ray origin
        let x = pos.0 / cam.proj.dims.0 as f64;
        let y = pos.1 / cam.proj.dims.1 as f64;
        let origin = lower_left + x * horizontal + y * vertical;

        // The direction is simply the forward direction of the camera.
        let ray = Ray::new(origin, dist);

        // Run hittests on all objects, keeping the closest
        let (mut res, mut closest) = (None, f64::INFINITY);
        for (i, obj) in world.objs.iter().enumerate() {
            let Some(orig) = &obj.orig else { continue };
            if let Some(hit) = orig.hit_full(ray, 0.0, closest, &Environment { air_refraction_index: 0.0, background: Background::None }) {
                if hit.data.t < closest {
                    res = Some(i);
                    closest = hit.data.t;
                }
            }
        }
        res
    }
}
