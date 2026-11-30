//  COLOR.rs
//    by Lut99
//
//  Description:
//!   Provides the [`Color`] struct, which we use to represent a color value.
//!
//!   Note that this struct is quite similar to [`crate::vec3::Vec3`],
//!   but it's here for Software Engineering purposes.
//

use std::fmt::{Display, Formatter, Result as FResult};
use std::ops::{Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign};

#[cfg(feature = "image")]
use image::Rgba;
#[cfg(feature = "serde")]
use serde::de::{self, Deserializer, Visitor};
#[cfg(feature = "serde")]
use serde::ser::{SerializeTuple as _, Serializer};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::fty;


/***** LIBRARY *****/
/// Defines an RGBA color quadruplet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    /// The red color channel / index 0.
    pub r: fty,
    /// The green color channel / index 1.
    pub g: fty,
    /// The blue color channel / index 2.
    pub b: fty,
    /// The alpha channel / index 3.
    pub a: fty,
}

impl Color {
    /// Black color.
    pub const BLACK: Self = Self { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
}

impl Default for Color {
    #[inline]
    fn default() -> Self { Self::zeroes() }
}
impl Color {
    /// Constructor for the Color.
    ///
    /// # Arguments
    /// - `red`: The red color channel value for this Color.
    /// - `green`: The green color channel value for this Color.
    /// - `blue`: The blue color channel value for this Color.
    /// - `alpha`: The alpha channel value for this Color.
    ///
    /// # Returns
    /// A new instance of Self with the given color values.
    #[inline]
    pub fn new(red: impl Into<fty>, green: impl Into<fty>, blue: impl Into<fty>, alpha: impl Into<fty>) -> Self {
        Self { r: red.into(), g: green.into(), b: blue.into(), a: alpha.into() }
    }

    /// Constructor for the Color that initializes it to all-zeroes.
    ///
    /// # Returns
    /// A new instance of Self with only 0's in it.
    #[inline]
    pub fn zeroes() -> Self { Self { r: 0.0, g: 0.0, b: 0.0, a: 0.0 } }



    /// Returns this Color, but any computed NaNs are set to 0.0
    ///
    /// # Returns
    /// A new `Color` without [`fty::NAN`].
    pub const fn prune_nans(&self) -> Self {
        Self {
            r: if self.r.is_nan() { 0.0 } else { self.r },
            g: if self.g.is_nan() { 0.0 } else { self.g },
            b: if self.b.is_nan() { 0.0 } else { self.b },
            a: if self.a.is_nan() { 0.0 } else { self.a },
        }
    }

    /// Returns this Color, but with the alpha set to 1.0.
    ///
    /// # Returns
    /// A new `Color` instance with the same RGB-values, but with alpha set to 1.0.
    pub const fn opaque(&self) -> Self { Self { r: self.r, g: self.g, b: self.b, a: 1.0 } }

    /// Returns this Color, but with all its values clamped in the [0.0, 1.0] range.
    ///
    /// # Returns
    /// A new `Color` instance with the same RGBA-values, but clamped where necessary.
    pub const fn clamp(&self) -> Self {
        Self { r: self.r.clamp(0.0, 1.0), g: self.g.clamp(0.0, 1.0), b: self.b.clamp(0.0, 1.0), a: self.a.clamp(0.0, 1.0) }
    }

    /// Returns this Color corrected for gamma.
    ///
    /// # Returns
    /// A new `Color` instance with the same RGB-values, but corrected for gamma. The alpha channel is passed as-is.
    pub fn gamma(&self) -> Self {
        Self { r: fty::max(0.0, self.r.sqrt()), g: fty::max(0.0, self.g.sqrt()), b: fty::max(0.0, self.b.sqrt()), a: self.a }
    }
}

impl Neg for Color {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self::Output { Self { r: -self.r, g: -self.g, b: -self.b, a: -self.a } }
}

impl Add for Color {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self::Output { Self { r: self.r + rhs.r, g: self.g + rhs.g, b: self.b + rhs.b, a: self.a + rhs.a } }
}
impl AddAssign for Color {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.r += rhs.r;
        self.g += rhs.g;
        self.b += rhs.b;
        self.a += rhs.a;
    }
}
impl Sub for Color {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output { Self { r: self.r - rhs.r, g: self.g - rhs.g, b: self.b - rhs.b, a: self.a - rhs.a } }
}
impl SubAssign for Color {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.r -= rhs.r;
        self.g -= rhs.g;
        self.b -= rhs.b;
        self.a -= rhs.a;
    }
}
impl Mul for Color {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self::Output { Self { r: self.r * rhs.r, g: self.g * rhs.g, b: self.b * rhs.b, a: self.a * rhs.a } }
}
impl MulAssign for Color {
    #[inline]
    fn mul_assign(&mut self, rhs: Self) {
        self.r *= rhs.r;
        self.g *= rhs.g;
        self.b *= rhs.b;
        self.a *= rhs.a;
    }
}
impl Div for Color {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Self) -> Self::Output { Self { r: self.r / rhs.r, g: self.g / rhs.g, b: self.b / rhs.b, a: self.a / rhs.a } }
}
impl DivAssign for Color {
    #[inline]
    fn div_assign(&mut self, rhs: Self) {
        self.r /= rhs.r;
        self.g /= rhs.g;
        self.b /= rhs.b;
        self.a /= rhs.a;
    }
}

impl Add<fty> for Color {
    type Output = Self;

    #[inline]
    fn add(self, rhs: fty) -> Self::Output { Self { r: self.r + rhs, g: self.g + rhs, b: self.b + rhs, a: self.a + rhs } }
}
impl AddAssign<fty> for Color {
    #[inline]
    fn add_assign(&mut self, rhs: fty) {
        self.r += rhs;
        self.g += rhs;
        self.b += rhs;
        self.a += rhs;
    }
}
impl Sub<fty> for Color {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: fty) -> Self::Output { Self { r: self.r - rhs, g: self.g - rhs, b: self.b - rhs, a: self.a - rhs } }
}
impl SubAssign<fty> for Color {
    #[inline]
    fn sub_assign(&mut self, rhs: fty) {
        self.r -= rhs;
        self.g -= rhs;
        self.b -= rhs;
        self.a -= rhs;
    }
}
impl Mul<fty> for Color {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: fty) -> Self::Output { Self { r: self.r * rhs, g: self.g * rhs, b: self.b * rhs, a: self.a * rhs } }
}
impl MulAssign<fty> for Color {
    #[inline]
    fn mul_assign(&mut self, rhs: fty) {
        self.r *= rhs;
        self.g *= rhs;
        self.b *= rhs;
        self.a *= rhs;
    }
}
impl Div<fty> for Color {
    type Output = Self;

    #[inline]
    fn div(self, rhs: fty) -> Self::Output { Self { r: self.r / rhs, g: self.g / rhs, b: self.b / rhs, a: self.a / rhs } }
}
impl DivAssign<fty> for Color {
    #[inline]
    fn div_assign(&mut self, rhs: fty) {
        self.r /= rhs;
        self.g /= rhs;
        self.b /= rhs;
        self.a /= rhs;
    }
}

impl Add<Color> for fty {
    type Output = Color;

    #[inline]
    fn add(self, rhs: Color) -> Self::Output { Color { r: self + rhs.r, g: self + rhs.g, b: self + rhs.b, a: self + rhs.a } }
}
impl Sub<Color> for fty {
    type Output = Color;

    #[inline]
    fn sub(self, rhs: Color) -> Self::Output { Color { r: self + rhs.r, g: self - rhs.g, b: self - rhs.b, a: self + rhs.a } }
}
impl Mul<Color> for fty {
    type Output = Color;

    #[inline]
    fn mul(self, rhs: Color) -> Self::Output { Color { r: self * rhs.r, g: self * rhs.g, b: self * rhs.b, a: self + rhs.a } }
}
impl Div<Color> for fty {
    type Output = Color;

    #[inline]
    fn div(self, rhs: Color) -> Self::Output { Color { r: self / rhs.r, g: self / rhs.g, b: self / rhs.b, a: self + rhs.a } }
}

impl Index<usize> for Color {
    type Output = fty;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.r,
            1 => &self.g,
            2 => &self.b,
            3 => &self.a,
            i => {
                panic!("Index '{i}' is out-of-range for Color");
            },
        }
    }
}
impl IndexMut<usize> for Color {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0 => &mut self.r,
            1 => &mut self.g,
            2 => &mut self.b,
            3 => &mut self.a,
            i => {
                panic!("Index '{i}' is out-of-range for Color");
            },
        }
    }
}


#[cfg(feature = "serde")]
impl Serialize for Color {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // Start serializing it as a tuple
        let mut tup = serializer.serialize_tuple(4)?;
        tup.serialize_element(&self.r)?;
        tup.serialize_element(&self.g)?;
        tup.serialize_element(&self.b)?;
        tup.serialize_element(&self.a)?;
        tup.end()
    }
}
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Color {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        /// Visitor for a Color
        struct ColorVisitor;
        impl<'de> Visitor<'de> for ColorVisitor {
            type Value = Color;

            #[inline]
            fn expecting(&self, f: &mut Formatter) -> FResult { write!(f, "an RGBA-color") }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: de::SeqAccess<'de>,
            {
                // Parse three to four elements
                let r: fty = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
                let g: fty = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;
                let b: fty = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(2, &self))?;
                let a: fty = seq.next_element()?.unwrap_or(1.0);

                // Construct the Color
                Ok(Color { r, g, b, a })
            }
        }

        // Call the visitor
        deserializer.deserialize_seq(ColorVisitor)
    }
}
impl Display for Color {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { write!(f, "({},{},{},{})", self.r, self.g, self.b, self.a) }
}

impl AsRef<Color> for Color {
    #[inline]
    fn as_ref(&self) -> &Self { self }
}
impl AsMut<Color> for Color {
    #[inline]
    fn as_mut(&mut self) -> &mut Self { self }
}
impl From<&Color> for Color {
    #[inline]
    fn from(value: &Color) -> Self { *value }
}
impl From<&mut Color> for Color {
    #[inline]
    fn from(value: &mut Color) -> Self { *value }
}

#[cfg(feature = "image")]
impl From<Color> for Rgba<u8> {
    #[inline]
    fn from(value: Color) -> Self { Self([(255.0 * value.r) as u8, (255.0 * value.g) as u8, (255.0 * value.b) as u8, (255.0 * value.a) as u8]) }
}
