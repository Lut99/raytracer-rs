//  MATH.rs
//    by Lut99
//
//  Description:
//!   Raytracer-specific math build on top of [`math`]. Crazy, right.
//

// Declare the submodules
pub mod aabb;
pub mod camera;
pub mod onb;
pub mod ray;

// (Re-)Exports
pub use aabb::AABB;
pub use camera::Camera;
pub use math::{Color, Deg, Interval, PI, Rad, Vec3, fty, random};
pub use onb::ONB;
pub use ray::Ray;
