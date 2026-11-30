//  DIFFUSE.rs
//    by Lut99
//
//  Created:
//    05 May 2023, 10:50:32
//  Last edited:
//    06 May 2023, 11:34:15
//  Auto updated?
//    Yes
//
//  Description:
//!   Implements various kinds of diffuse-like materials, all with
//!   slightly different methods of "randomly" bouncing rays.
//

use std::convert::Infallible;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::super::Loadable;
use super::super::objects::HitData;
use super::super::objects::pdf::{CosinePDF, PDF as _};
use super::super::scene::Environment;
use super::super::textures::{Texture, Textured};
use super::{ScatterRecord, Scattering};
use crate::math::{Color, ONB, PI, Ray, Vec3, fty, random};


/***** HELPER FUNCTIONS *****/
/// Generates a random, uniformly sampled vector in a unit sphere around the origin.
///
/// # Returns
/// A new [`Vec3`] that represents the random vector.
pub fn random3_uniform() -> Vec3 {
    // // Generate the three coordinates randomly
    // let res: Vec3 = Vec3 { x: fastrand::fty(), y: fastrand::fty(), z: fastrand::fty() };

    // // Always return a unit vector version of this vector
    // res.unit()

    // We'll use a loop - sadly
    loop {
        let p = Vec3::randint(-1.0, 1.0);
        let lensq = p.length2();
        if lensq > 1e-160 && lensq <= 1.0 {
            return p / lensq.sqrt();
        }
    }
}

/// Generates a random, uniformly sampled vector on a hemisphere w.r.t. the normal.
#[inline]
pub fn random3_on_hemisphere(normal: Vec3) -> Vec3 {
    let on_unit_sphere: Vec3 = random3_uniform();
    if on_unit_sphere.dot(normal) > 0.0 { on_unit_sphere } else { -on_unit_sphere }
}

/// Generates a random, uniformly sampled vector in a unit sphere around the origin.
///
/// Except that this math is much more complex yet robust.
///
/// # Returns
/// A new [`Vec3`] that represents the random vector.
pub fn random3_cosine_direction() -> Vec3 {
    let r1 = random::fty();
    let r2 = random::fty();
    let r2_sqrt = r2.sqrt();
    let phi = 2.0 * PI * r1;
    let x = phi.cos() * r2_sqrt;
    let y = phi.sin() * r2_sqrt;
    let z = (1.0 - r2).sqrt();
    Vec3::new(x, y, z)
}



/// Implements the PDF used by Lambertian scattering.
#[inline]
pub fn lambertian_pdf(record: &HitData, scattered: Ray, env: &Environment) -> fty {
    let pdf = CosinePDF { onb: ONB::from_single_axis(record.normal) };
    pdf.value(scattered, env)
}





/***** LIBRARY *****/
/// Implements the laziest diffuse material, which simply uniformly bounces the ray off of its surface.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Diffuse {
    /// The color of the material.
    pub color: Color,
}
impl Loadable for Diffuse {
    type Error = Infallible;

    #[inline]
    fn load(&mut self, _dir: &Path) -> Result<(), Self::Error> { Ok(()) }
}
impl Scattering for Diffuse {
    type PDF = Infallible;

    #[inline]
    fn scatter(&self, _ray: Ray, record: &HitData, _env: &Environment) -> Option<ScatterRecord<Self::PDF>> {
        // Return a ray scattered in a random direction
        let direction: Vec3 = random3_on_hemisphere(record.normal);
        // 1.0 / (2.0 * PI)
        Some(ScatterRecord::from_ray(self.color, Ray::new(record.hit, direction)))
    }
}



/// A diffuse material that emits light in all directions instead of scattering it.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct DiffuseLight {
    /// The color of the light.
    pub color: Color,
}
impl Loadable for DiffuseLight {
    type Error = Infallible;

    #[inline]
    fn load(&mut self, _dir: &Path) -> Result<(), Self::Error> { Ok(()) }
}
impl Scattering for DiffuseLight {
    type PDF = Infallible;

    #[inline]
    fn emitted(&self, _rec: &HitData) -> Color { self.color }
}



/// A diffuse material with truer scattering.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Lambertian {
    /// The color of the material.
    pub color: Color,
}
impl Loadable for Lambertian {
    type Error = Infallible;

    #[inline]
    fn load(&mut self, _dir: &Path) -> Result<(), Self::Error> { Ok(()) }
}
impl Scattering for Lambertian {
    type PDF = CosinePDF;

    #[inline]
    fn pdf(&self, _ray: Ray, record: &HitData, env: &Environment, scattered: Ray) -> fty { lambertian_pdf(record, scattered, env) }

    #[inline]
    fn scatter(&self, _ray: Ray, record: &HitData, _env: &Environment) -> Option<ScatterRecord<Self::PDF>> {
        Some(ScatterRecord::from_pdf(self.color, CosinePDF { onb: ONB::from_single_axis(record.normal) }))
    }
}



/// A diffuse material with truer scattering a texture.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct LambertianTexture<T = Texture> {
    /// The texture to scatter.
    pub texture: T,
}
impl<T: Loadable> Loadable for LambertianTexture<T> {
    type Error = T::Error;

    #[inline]
    fn load(&mut self, dir: &Path) -> Result<(), Self::Error> { self.texture.load(dir) }
}
impl<T: Textured> Scattering for LambertianTexture<T> {
    type PDF = CosinePDF;

    #[inline]
    fn pdf(&self, _ray: Ray, record: &HitData, env: &Environment, scattered: Ray) -> fty { lambertian_pdf(record, scattered, env) }

    #[inline]
    fn scatter(&self, _ray: Ray, record: &HitData, _env: &Environment) -> Option<ScatterRecord<Self::PDF>> {
        Some(ScatterRecord::from_pdf(self.texture.value(record.uv, record.hit), CosinePDF { onb: ONB::from_single_axis(record.normal) }))
    }
}
