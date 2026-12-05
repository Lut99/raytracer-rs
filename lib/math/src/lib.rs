//  RAYTRACER MATH.rs
//    by Lut99
//
//  Description:
//!   The math of `raytracer-rs` separated into a separate crate. Weeeeee!
//

// Modules
mod color;
mod interval;
#[cfg(feature = "rasterizer")]
mod mat4;
#[cfg(feature = "random")]
pub mod random;
mod rotation;
mod vec3;
mod vec4;

// Exports
pub use color::Color;
pub use interval::Interval;
#[cfg(feature = "rasterizer")]
pub use mat4::Mat4;
pub use rotation::{Deg, Rad};
pub use vec3::Vec3;
pub use vec4::Vec4;


/***** TYPES *****/
/// The floating-point type used throughout the library.
#[allow(non_camel_case_types)]
pub type fty = f64;





/***** CONSTANTS *****/
/// Mathmatical pi(e).
pub const PI: fty = std::f64::consts::PI;
