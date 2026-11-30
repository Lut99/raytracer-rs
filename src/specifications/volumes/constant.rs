//  CONSTANT.rs
//    by Lut99
//
//  Description:
//!   Defines volumes that have a constant density.
//

use serde::{Deserialize, Serialize};

use super::super::materials::{Isotropic, ScatterRecord, Scattering};
use super::super::objects::HitData;
use super::super::scene::Environment;
use super::Volumizing;
use crate::math::{Color, Ray, Vec3, fty, random};


/***** LIBRARY *****/
/// Defines a constant density volume, i.e., a volume which is just as likely to hit everywhere in it.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct ConstantDensity {
    /// The density of the volume.
    pub density: fty,
    /// The "material" (not really a choice) that will scatter according to the constant density.
    #[serde(flatten)]
    pub phase_function: Isotropic,
}

// Interfaces
impl Scattering for ConstantDensity {
    type PDF = <Isotropic as Scattering>::PDF;

    #[track_caller]
    #[inline]
    fn pdf(&self, ray: Ray, record: &HitData, env: &Environment, scattered: Ray) -> fty { self.phase_function.pdf(ray, record, env, scattered) }

    #[track_caller]
    #[inline]
    fn emitted(&self, rec: &HitData) -> Color { self.phase_function.emitted(rec) }

    #[track_caller]
    #[inline]
    fn scatter(&self, ray: Ray, record: &HitData, env: &Environment) -> Option<ScatterRecord<Self::PDF>> {
        self.phase_function.scatter(ray, record, env)
    }
}
impl Volumizing for ConstantDensity {
    fn volumize(&self, ray: crate::math::Ray, t1: fty, t2: fty) -> Option<HitData> {
        // Compute a random hitpoint in the gas (or outside of it)
        let ray_len: fty = ray.direct.length();
        let dist_in_boundary: fty = (t2 - t1) * ray_len;
        let hit_dist: fty = (-1.0 / self.density) * random::fty().ln();
        if hit_dist > dist_in_boundary {
            // No hit, the ray passes through.
            // Unless...? - if the shape is not convex, it may re-enter the material here!
            // TODO
            return None;
        }

        // Else, we compute a hit with a random scatter (the material)
        let t: fty = t1 + hit_dist / ray_len;
        // NOTE: The last two values are arbitrary for gasses.
        Some(HitData::new(ray, ray.at(t), t, Vec3::new(1.0, 0.0, 0.0), (0.0, 0.0)))
    }
}
