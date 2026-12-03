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
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::{PI, fty};


/***** AUXILLARY *****/
/// Defines something in degrees.
#[derive(Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct Deg(fty);

// Constructors
impl Default for Deg {
    #[inline(always)]
    fn default() -> Self { Self::new(0.0) }
}
impl Deg {
    /// Constructor for Deg.
    #[inline(always)]
    pub const fn new(angle: fty) -> Self { Self(angle % 360.0) }
}

// Ops
impl Debug for Deg {
    #[inline(always)]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { write!(f, "{}°", self.0) }
}

impl Deg {
    /// Performs addition on two angles in degrees.
    #[inline(always)]
    pub const fn add(self, rhs: Self) -> Self { self.add_f(rhs.0) }

    /// Performs addition on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn add_mut(&mut self, rhs: Self) -> &mut Self { self.add_f_mut(rhs.0) }

    /// Performs addition on two angles, one in degrees.
    #[inline(always)]
    pub const fn add_f(self, rhs: fty) -> Self { Self((self.0 + rhs) % 360.0) }

    /// Performs addition on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn add_f_mut(&mut self, rhs: fty) -> &mut Self {
        self.0 += rhs;
        self.0 %= 360.0;
        self
    }
}
impl Add for Deg {
    type Output = Self;
    #[inline(always)]
    fn add(self, rhs: Self) -> Self::Output { self.add(rhs) }
}
impl AddAssign for Deg {
    #[inline(always)]
    fn add_assign(&mut self, rhs: Self) { self.add_mut(rhs); }
}
impl Add<fty> for Deg {
    type Output = Self;
    #[inline(always)]
    fn add(self, rhs: fty) -> Self::Output { self.add_f(rhs) }
}
impl AddAssign<fty> for Deg {
    #[inline(always)]
    fn add_assign(&mut self, rhs: fty) { self.add_f_mut(rhs); }
}

impl Deg {
    /// Performs subtraction on two angles in degrees.
    #[inline(always)]
    pub const fn sub(self, rhs: Self) -> Self { self.sub_f(rhs.0) }

    /// Performs subtraction on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn sub_mut(&mut self, rhs: Self) -> &mut Self { self.sub_f_mut(rhs.0) }

    /// Performs subtraction on two angles, one in degrees.
    #[inline(always)]
    pub const fn sub_f(self, rhs: fty) -> Self { Self((self.0 - rhs) % 360.0) }

    /// Performs subtraction on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn sub_f_mut(&mut self, rhs: fty) -> &mut Self {
        self.0 -= rhs;
        self.0 %= 360.0;
        self
    }
}
impl Neg for Deg {
    type Output = Self;
    #[inline(always)]
    fn neg(self) -> Self::Output { Self(-self.0) }
}
impl Sub for Deg {
    type Output = Self;
    #[inline(always)]
    fn sub(self, rhs: Self) -> Self::Output { self.sub(rhs) }
}
impl SubAssign for Deg {
    #[inline(always)]
    fn sub_assign(&mut self, rhs: Self) { self.sub_mut(rhs); }
}
impl Sub<fty> for Deg {
    type Output = Self;
    #[inline(always)]
    fn sub(self, rhs: fty) -> Self::Output { self.sub_f(rhs) }
}
impl SubAssign<fty> for Deg {
    #[inline(always)]
    fn sub_assign(&mut self, rhs: fty) { self.sub_f_mut(rhs); }
}

impl Deg {
    /// Performs multiplication on two angles in degrees.
    #[inline(always)]
    pub const fn mul(self, rhs: Self) -> Self { self.mul_f(rhs.0) }

    /// Performs multiplication on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn mul_mut(&mut self, rhs: Self) -> &mut Self { self.mul_f_mut(rhs.0) }

    /// Performs multiplication on two angles, one in degrees.
    #[inline(always)]
    pub const fn mul_f(self, rhs: fty) -> Self { Self((self.0 * rhs) % 360.0) }

    /// Performs multiplication on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn mul_f_mut(&mut self, rhs: fty) -> &mut Self {
        self.0 *= rhs;
        self.0 %= 360.0;
        self
    }
}
impl Mul for Deg {
    type Output = Self;
    #[inline(always)]
    fn mul(self, rhs: Self) -> Self::Output { self.mul(rhs) }
}
impl MulAssign for Deg {
    #[inline(always)]
    fn mul_assign(&mut self, rhs: Self) { self.mul_mut(rhs); }
}
impl Mul<fty> for Deg {
    type Output = Self;
    #[inline(always)]
    fn mul(self, rhs: fty) -> Self::Output { self.mul_f(rhs) }
}
impl MulAssign<fty> for Deg {
    #[inline(always)]
    fn mul_assign(&mut self, rhs: fty) { self.mul_f_mut(rhs); }
}

impl Deg {
    /// Performs division on two angles in degrees.
    #[inline(always)]
    pub const fn div(self, rhs: Self) -> Self { self.div_f(rhs.0) }

    /// Performs division on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn div_mut(&mut self, rhs: Self) -> &mut Self { self.div_f_mut(rhs.0) }

    /// Performs division on two angles, one in degrees.
    #[inline(always)]
    pub const fn div_f(self, rhs: fty) -> Self { Self((self.0 / rhs) % 360.0) }

    /// Performs division on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn div_f_mut(&mut self, rhs: fty) -> &mut Self {
        self.0 /= rhs;
        self.0 %= 360.0;
        self
    }
}
impl Div for Deg {
    type Output = Self;
    #[inline(always)]
    fn div(self, rhs: Self) -> Self::Output { self.div(rhs) }
}
impl DivAssign for Deg {
    #[inline(always)]
    fn div_assign(&mut self, rhs: Self) { self.div_mut(rhs); }
}
impl Div<fty> for Deg {
    type Output = Self;
    #[inline(always)]
    fn div(self, rhs: fty) -> Self::Output { self.div_f(rhs) }
}
impl DivAssign<fty> for Deg {
    #[inline(always)]
    fn div_assign(&mut self, rhs: fty) { self.div_f_mut(rhs); }
}

impl Deg {
    /// Returns this Deg as a regular floating-point number.
    #[inline(always)]
    pub const fn as_fty(self) -> fty { self.0 }
}

// Serde
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Deg {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct DegVisitor;
        impl<'de> serde::de::Visitor<'de> for DegVisitor {
            type Value = Deg;

            #[inline(always)]
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "an angle in degrees") }

            #[inline(always)]
            fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(Deg(v % 360.0))
            }
        }

        deserializer.deserialize_f64(DegVisitor)
    }
}

// Conversion
impl From<fty> for Deg {
    #[inline(always)]
    fn from(value: fty) -> Self { Self(value % 360.0) }
}
impl From<Rad> for Deg {
    #[inline(always)]
    fn from(value: Rad) -> Self { Self((value.0 * 180.0 / PI) % 360.0) }
}



/// Defines something in radians.
#[derive(Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct Rad(fty);

// Constructors
impl Default for Rad {
    #[inline(always)]
    fn default() -> Self { Self::new(0.0) }
}
impl Rad {
    /// Constructor for Deg.
    #[inline(always)]
    pub const fn new(angle: fty) -> Self { Self(angle % (2.0 * PI)) }
}

// Ops
impl Debug for Rad {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { write!(f, "{}π", self.0 / PI) }
}

impl Rad {
    /// Performs addition on two angles in degrees.
    #[inline(always)]
    pub const fn add(self, rhs: Self) -> Self { self.add_f(rhs.0) }

    /// Performs addition on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn add_mut(&mut self, rhs: Self) -> &mut Self { self.add_f_mut(rhs.0) }

    /// Performs addition on two angles, one in degrees.
    #[inline(always)]
    pub const fn add_f(self, rhs: fty) -> Self { Self((self.0 + rhs) % (2.0 * PI)) }

    /// Performs addition on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn add_f_mut(&mut self, rhs: fty) -> &mut Self {
        self.0 += rhs;
        self.0 %= 2.0 * PI;
        self
    }
}
impl Add for Rad {
    type Output = Self;
    #[inline(always)]
    fn add(self, rhs: Self) -> Self::Output { self.add(rhs) }
}
impl AddAssign for Rad {
    #[inline(always)]
    fn add_assign(&mut self, rhs: Self) { self.add_mut(rhs); }
}
impl Add<fty> for Rad {
    type Output = Self;
    #[inline(always)]
    fn add(self, rhs: fty) -> Self::Output { self.add_f(rhs) }
}
impl Add<Rad> for fty {
    type Output = Rad;
    #[inline(always)]
    fn add(self, rhs: Rad) -> Self::Output { Rad::new(self + rhs.0) }
}
impl AddAssign<fty> for Rad {
    #[inline(always)]
    fn add_assign(&mut self, rhs: fty) { self.add_f_mut(rhs); }
}

impl Rad {
    /// Performs subtraction on two angles in degrees.
    #[inline(always)]
    pub const fn sub(self, rhs: Self) -> Self { self.sub_f(rhs.0) }

    /// Performs subtraction on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn sub_mut(&mut self, rhs: Self) -> &mut Self { self.sub_f_mut(rhs.0) }

    /// Performs subtraction on two angles, one in degrees.
    #[inline(always)]
    pub const fn sub_f(self, rhs: fty) -> Self { Self((self.0 - rhs) % (2.0 * PI)) }

    /// Performs subtraction on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn sub_f_mut(&mut self, rhs: fty) -> &mut Self {
        self.0 -= rhs;
        self.0 %= 2.0 * PI;
        self
    }
}
impl Neg for Rad {
    type Output = Self;
    #[inline(always)]
    fn neg(self) -> Self::Output { Self(-self.0) }
}
impl Sub for Rad {
    type Output = Self;
    #[inline(always)]
    fn sub(self, rhs: Self) -> Self::Output { self.sub(rhs) }
}
impl SubAssign for Rad {
    #[inline(always)]
    fn sub_assign(&mut self, rhs: Self) { self.sub_mut(rhs); }
}
impl Sub<fty> for Rad {
    type Output = Self;
    #[inline(always)]
    fn sub(self, rhs: fty) -> Self::Output { self.sub_f(rhs) }
}
impl Sub<Rad> for fty {
    type Output = Rad;
    #[inline(always)]
    fn sub(self, rhs: Rad) -> Self::Output { Rad::new(self - rhs.0) }
}
impl SubAssign<fty> for Rad {
    #[inline(always)]
    fn sub_assign(&mut self, rhs: fty) { self.sub_f_mut(rhs); }
}

impl Rad {
    /// Performs multiplication on two angles in degrees.
    #[inline(always)]
    pub const fn mul(self, rhs: Self) -> Self { self.mul_f(rhs.0) }

    /// Performs multiplication on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn mul_mut(&mut self, rhs: Self) -> &mut Self { self.mul_f_mut(rhs.0) }

    /// Performs multiplication on two angles, one in degrees.
    #[inline(always)]
    pub const fn mul_f(self, rhs: fty) -> Self { Self((self.0 * rhs) % (2.0 * PI)) }

    /// Performs multiplication on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn mul_f_mut(&mut self, rhs: fty) -> &mut Self {
        self.0 *= rhs;
        self.0 %= 2.0 * PI;
        self
    }
}
impl Mul for Rad {
    type Output = Self;
    #[inline(always)]
    fn mul(self, rhs: Self) -> Self::Output { self.mul(rhs) }
}
impl MulAssign for Rad {
    #[inline(always)]
    fn mul_assign(&mut self, rhs: Self) { self.mul_mut(rhs); }
}
impl Mul<fty> for Rad {
    type Output = Self;
    #[inline(always)]
    fn mul(self, rhs: fty) -> Self::Output { self.mul_f(rhs) }
}
impl Mul<Rad> for fty {
    type Output = Rad;
    #[inline(always)]
    fn mul(self, rhs: Rad) -> Self::Output { Rad::new(self * rhs.0) }
}
impl MulAssign<fty> for Rad {
    #[inline(always)]
    fn mul_assign(&mut self, rhs: fty) { self.mul_f_mut(rhs); }
}

impl Rad {
    /// Performs division on two angles in degrees.
    #[inline(always)]
    pub const fn div(self, rhs: Self) -> Self { self.div_f(rhs.0) }

    /// Performs division on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn div_mut(&mut self, rhs: Self) -> &mut Self { self.div_f_mut(rhs.0) }

    /// Performs division on two angles, one in degrees.
    #[inline(always)]
    pub const fn div_f(self, rhs: fty) -> Self { Self((self.0 / rhs) % (2.0 * PI)) }

    /// Performs division on two angles in degrees in-place on the LHS.
    #[inline(always)]
    pub const fn div_f_mut(&mut self, rhs: fty) -> &mut Self {
        self.0 /= rhs;
        self.0 %= 2.0 * PI;
        self
    }
}
impl Div for Rad {
    type Output = Self;
    #[inline(always)]
    fn div(self, rhs: Self) -> Self::Output { self.div(rhs) }
}
impl DivAssign for Rad {
    #[inline(always)]
    fn div_assign(&mut self, rhs: Self) { self.div_mut(rhs); }
}
impl Div<fty> for Rad {
    type Output = Self;
    #[inline(always)]
    fn div(self, rhs: fty) -> Self::Output { self.div_f(rhs) }
}
impl Div<Rad> for fty {
    type Output = Rad;
    #[inline(always)]
    fn div(self, rhs: Rad) -> Self::Output { Rad::new(self / rhs.0) }
}
impl DivAssign<fty> for Rad {
    #[inline(always)]
    fn div_assign(&mut self, rhs: fty) { self.div_f_mut(rhs); }
}

impl Rad {
    /// Computes [`fty::sin()`] for Radians.
    #[inline(always)]
    pub fn sin(self) -> Self { Self(self.0.sin() % (2.0 * PI)) }

    /// Computes [`fty::cos()`] for Radians.
    #[inline(always)]
    pub fn cos(self) -> Self { Self(self.0.cos() % (2.0 * PI)) }

    /// Computes [`fty::tan()`] for Radians.
    #[inline(always)]
    pub fn tan(self) -> Self { Self(self.0.tan() % (2.0 * PI)) }

    /// Returns this Rad as a regular floating-point number.
    #[inline(always)]
    pub const fn as_fty(self) -> fty { self.0 }
}

// Serde
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Rad {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct RadVisitor;
        impl<'de> serde::de::Visitor<'de> for RadVisitor {
            type Value = Rad;

            #[inline(always)]
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "an angle in radians") }

            #[inline(always)]
            fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(Rad(v % (2.0 * PI)))
            }
        }

        deserializer.deserialize_f64(RadVisitor)
    }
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
