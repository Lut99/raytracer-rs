//  RAYTRACER MATH.rs
//    by Lut99
//
//  Description:
//!   The math of `raytracer-rs` separated into a separate crate. Weeeeee!
//

// Modules
pub mod color;
pub mod interval;
#[cfg(feature = "random")]
pub mod random;
pub mod vec3;

// Exports
pub use color::Color;
pub use interval::Interval;
pub use vec3::Vec3;


/***** TYPES *****/
/// The floating-point type used throughout the library.
#[allow(non_camel_case_types)]
pub type fty = f64;





/***** CONSTANTS *****/
/// Mathmatical pi(e).
pub const PI: fty = std::f64::consts::PI;
