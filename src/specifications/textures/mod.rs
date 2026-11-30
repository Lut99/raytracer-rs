//  TEXTURES.rs
//    by Lut99
//
//  Description:
//!   Implements supported textures.
//

// Modules
pub mod checker;
pub mod gradient;
pub mod image;

// Imports
use std::path::Path;

pub use checker::{Checker, SpatialChecker};
pub use gradient::Gradient;
pub use image::Image;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::Loadable;
use crate::math::{Color, Vec3, fty};


/***** INTERFACES *****/
/// Denotes something that is a texture - i.e., maps ray hit coordinates to a color.
pub trait Textured {
    /// Returns the color of this texture at the given hit coordinate.
    ///
    /// # Arguments
    /// - `uv`: The hit coordinates mapped to the space of the object.
    /// - `p`: The point (in space) where the ray hit the object. I.e., some absolute position.
    ///
    /// # Returns
    /// A [`Color`] describing the color of the texture at that location.
    fn value(&self, uv: (fty, fty), p: Vec3) -> Color;
}





/***** LIBRARY *****/
macro_rules! texture_impl {
    // Default error type insertion
    (__ { $(#[$($fattrs:tt)*])* $ftex:ident $(, $(#[$($rattrs:tt)*])* $rtex:ident $(( $rerrty:ty ))?)* } { $($(#[$($attrs:tt)*])* $tex:ident ( $errty:ty )),* }) => {
        texture_impl!(__ {$($(#[$($rattrs)*])* $rtex $(($rerrty))?),*} { $(#[$($fattrs)*])* $ftex (::std::convert::Infallible) $(, $(#[$($attrs)*])* $tex ($errty))* });
    };
    (__ { $(#[$($fattrs:tt)*])* $ftex:ident ($ferrty:ty) $(, $(#[$($rattrs:tt)*])* $rtex:ident $(( $rerrty:ty ))?)* } { $($(#[$($attrs:tt)*])* $tex:ident ( $errty:ty )),* }) => {
        texture_impl!(__ {$($(#[$($rattrs)*])* $rtex $(($rerrty))?),*} { $(#[$($fattrs)*])* $ftex ($ferrty) $(, $(#[$($attrs)*])* $tex ($errty))* });
    };


    // Actual impl
    (__ {} { $($(#[$($attrs:tt)*])* $tex:ident ( $errty:ty )),* }) => {
        /// Errors occurring when loading the texture.
        #[derive(Debug, Error)]
        pub enum Error {
            $(#[error("{0}")] $tex(#[source] $errty),)*
        }



        /// A runtime abstraction of all possible textures.
        #[derive(Clone, Debug, Deserialize, Serialize)]
        #[serde(tag = "type")]
        #[serde(rename_all = "snake_case")]
        pub enum Texture {
            $($(#[$($attrs)*])* $tex($tex),)*
        }

        // Interface
        impl Loadable for Texture {
            type Error = Error;

            #[inline]
            fn load(&mut self, dir: &Path) -> Result<(), Self::Error> {
                match self {
                    $(Self::$tex(t) => t.load(dir).map_err(Error::$tex),)*
                }
            }
        }
        impl Textured for Texture {
            #[inline]
            fn value(&self,uv: (fty, fty), p: Vec3) -> Color {
                match self {
                    $(Self::$tex(t) => t.value(uv, p),)*
                }
            }
        }
    };

    // Public interface
    ($($(#[$($attrs:tt)*])* $tex:ident $(( $errty:ty ))?),* $(,)?) => {
        texture_impl!(__ { $($(#[$($attrs)*])? $tex $(($errty))?),* } {});
    };
}
texture_impl!(
    /// A texture rendering as a checkerboard.
    Checker,
    /// A texture doing a color gradient.
    Gradient,
    /// A texture loaded from an image.
    Image(crate::render::image::Error),
    /// A texture rendering as a checkerboard but using spatial coordinates.
    SpatialChecker,
);
