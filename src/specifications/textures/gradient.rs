//  GRADIENT.rs
//    by Lut99
//
//  Description:
//!   Defines texture that implement a texture-coordinate based gradient.
//

use std::convert::Infallible;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::super::Loadable;
use super::Textured;
use crate::math::{Color, Vec3, fty};


/***** LIBRARY *****/
/// A gradient that goes from one color to the other.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Gradient {
    /// The one color.
    pub color1: Color,
    /// The other color.
    pub color2: Color,
}

// Interfaces
impl Loadable for Gradient {
    type Error = Infallible;

    #[inline]
    fn load(&mut self, _dir: &Path) -> Result<(), Self::Error> { Ok(()) }
}
impl Textured for Gradient {
    #[inline]
    fn value(&self, uv: (fty, fty), _p: Vec3) -> Color {
        // Compute the average gradient
        let f: fty = 0.5 * (uv.0 + uv.1);
        (1.0 - f) * self.color1 + f * self.color2
    }
}
