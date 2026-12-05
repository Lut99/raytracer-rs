//  MATH.rs
//    by Lut99
//
//  Description:
//!   Defines the math we need for the inspector.
//

// Modules
mod camera;
mod projection;

// (Re-)Exports
pub use camera::Camera;
pub use math::{Deg, Interval, Mat3, Mat4, Rad, Vec3, Vec4, fty};
pub use projection::Projection;
