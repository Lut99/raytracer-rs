//  ROTATION.rs
//    by Lut99
//
//  Description:
//!   A bit of a weird module in that it mostly provides functions - functions
//!   to do rotations.
//!
//!   It does export auxillary types like [`Deg`] and [`Rad`].
//

use std::fmt::{Debug, Formatter, Result as FResult};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::{PI, fty};


/***** AUXILLARY *****/
/// Defines something in degrees.
#[derive(Clone, Copy, PartialEq)]
pub struct Deg(pub fty);

// Ops
impl Debug for Deg {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { write!(f, "{}°", self.0) }
}

// Conversion
impl From<fty> for Deg {
    #[inline(always)]
    fn from(value: fty) -> Self { Self(value) }
}
impl From<Rad> for Deg {
    #[inline(always)]
    fn from(value: Rad) -> Self { Self(value.0 * 180.0 / PI) }
}



/// Defines something in radians.
#[derive(Clone, Copy, PartialEq)]
pub struct Rad(pub fty);

// Ops
impl Debug for Rad {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { write!(f, "{}π", self.0 / PI) }
}

// Conversion
impl From<fty> for Rad {
    #[inline(always)]
    fn from(value: fty) -> Self { Self(value) }
}
impl From<Deg> for Rad {
    #[inline(always)]
    fn from(value: Deg) -> Self { Self(value.0 * PI / 180.0) }
}
