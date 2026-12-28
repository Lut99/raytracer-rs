//  PROJECTION.rs
//    by Lut99
//
//  Description:
//!   A separated-out projection matrix since it recomputes less-often that
//!   the camera.
//!
//!   Not my idea, see
//!   <https://sotrh.github.io/learn-wgpu/intermediate/tutorial12-camera/#the-camera>
//!   :)
//

use super::{Interval, Mat4, Rad, fty};


/***** LIBRARY *****/
/// Defines the projection matrix (that flattens 3D objects to our 2D screen).
pub struct Projection {
    /// The dimensions of the viewport.
    pub dims:   (u32, u32),
    /// The aspect ratio of the viewport.
    pub aspect: f32,
    /// The vertical field-of-view
    pub vfov:   Rad,
    /// The interval of objects to render; anything outside of it is cut.
    pub z:      Interval,
}

// Constructors
impl Projection {
    /// Constructor for the Projection that computes the aspect ratio from viewport dimensions.
    ///
    /// # Arguments
    /// - `dims`: The dimensions of the viewport, as width x height.
    /// - `vfov`: The vertical field-of-view.
    /// - `z`: The [`Interval`] of objects to render; anything outside of it is cut.
    #[inline]
    pub fn new(dims: (u32, u32), vfov: impl Into<Rad>, z: Interval) -> Self {
        Self { dims, aspect: dims.0 as f32 / dims.1 as f32, vfov: vfov.into(), z }
    }
}

// Projection
impl Projection {
    /// Updates the internal aspect ratio when the viewport resizes.
    #[inline(always)]
    pub fn resize(&mut self, dims: (u32, u32)) -> &mut Self {
        self.dims = dims;
        self.aspect = dims.0 as f32 / dims.1 as f32;
        self
    }



    /// Computes a projection matrix.
    #[inline(always)]
    pub fn mat4(&self) -> Mat4 { Mat4::proj(self.aspect as fty, self.vfov, self.z) }
}
