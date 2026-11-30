//  RANDOM.rs
//    by Lut99
//
//  Description:
//!   Defines functions for generating random values.
//

use super::fty;
use crate::vec3::Vec3;


/***** LIBRARY *****/
/// Returns a random floating-point number in the range `[0, 1)`.
///
/// # Returns
/// A random [`fty`] in the range `0..1`.
#[inline]
pub fn fty() -> fty { fastrand::f64() }

/// Returns a random floating-point number in the range `[0, 1]`.
///
/// # Returns
/// A random [`fty`] in the range `0..=1`.
#[inline]
pub fn ftyinc() -> fty { fastrand::f64_inclusive() }

/// Returns a random floating-point number in the given range.
///
/// # Arguments
/// - `min`: The minimum value (inclusive).
/// - `max`: The maximum value (exclusive).
///
/// # Returns
/// A random [`fty`] in the range `[min, max)`.
#[inline]
#[cfg_attr(debug_assertions, track_caller)]
pub fn ftyint(min: fty, max: fty) -> fty {
    #[cfg(debug_assertions)]
    if min > max {
        panic!("Cannot draw a random number in empty range [{min}, {max})")
    }
    ((max - min) * fty()) + min
}



/// Returns a random index in the given range.
///
/// # Arguments
/// - `min`: The minimum value (inclusive).
/// - `max`: The maximum value (exclusive).
///
/// # Returns
/// A random [`fty`] in the range `[min, max)`.
#[inline]
#[cfg_attr(debug_assertions, track_caller)]
pub fn usizeint(min: usize, max: usize) -> usize {
    #[cfg(debug_assertions)]
    if min >= max {
        panic!("Cannot draw a random number in empty range [{min}, {max})")
    }
    fastrand::usize(min..max)
}



impl Vec3 {
    /// Returns a random 3D vector with each element the range `[0, 1)`.
    ///
    /// # Returns
    /// A random [`Vec3`] with each element in the range `0..1`.
    #[inline]
    pub fn rand() -> Vec3 { Vec3::new(fty(), fty(), fty()) }

    /// Returns a random 3D vector with each element the given range.
    ///
    /// # Arguments
    /// - `min`: The minimum value (inclusive).
    /// - `max`: The maximum value (exclusive).
    ///
    /// # Returns
    /// A random [`Vec3`] with each element in the range `[min, max)`.
    #[inline]
    pub fn randint(min: fty, max: fty) -> Vec3 { Vec3::new(ftyint(min, max), ftyint(min, max), ftyint(min, max)) }
}
