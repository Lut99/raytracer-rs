//  VECTOR 3D.rs
//    by Lut99
//
//  Description:
//!   Implements the [`Vec3`] class (and related) that we can use for 3D
//!   linear algebra.
//

use std::fmt::{Display, Formatter, Result as FResult};
use std::ops::{Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign};

#[cfg(feature = "serde")]
use serde::de::{self, Deserializer, Visitor};
#[cfg(feature = "serde")]
use serde::ser::{SerializeTuple as _, Serializer};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::fty;


/***** HELPER MACROS *****/
macro_rules! op_impl {
    ($trait:ident, $op:tt, $op_mut:tt) => {
        ::paste::paste! {
            impl Vec3 {
                #[doc = concat!("Constant evaluation of `", stringify!($op), "`.")]
                #[inline(always)]
                pub const fn [<$trait:snake>](self, other: Self) -> Self { Self::new(self.x $op other.x, self.y $op other.y, self.z $op other.z) }

                #[doc = concat!("Constant, in-place evaluation of `", stringify!($op), "`.")]
                #[inline(always)]
                pub const fn [<$trait:snake _mut>](&mut self, other: Self) -> &mut Self {
                    self.x $op_mut other.x;
                    self.y $op_mut other.y;
                    self.z $op_mut other.z;
                    self
                }

                #[doc = concat!("Constant evaluation of `", stringify!($op), "` with a constant.")]
                #[inline(always)]
                pub const fn [<$trait:snake _f>](self, other: fty) -> Self { Self::new(self.x $op other, self.y $op other, self.z $op other) }

                #[doc = concat!("Constant, in-place evaluation of `", stringify!($op), "` with a constant.")]
                #[inline(always)]
                pub const fn [<$trait:snake _f_mut>](&mut self, other: fty) -> &mut Self {
                    self.x $op_mut other;
                    self.y $op_mut other;
                    self.z $op_mut other;
                    self
                }
            }
            impl $trait<Self> for Vec3 {
                type Output = Self;
                #[inline(always)]
                fn [<$trait:snake>](self, other: Self) -> Self { self.[<$trait:snake>](other) }
            }
            impl [<$trait Assign>]<Self> for Vec3 {
                #[inline(always)]
                fn [<$trait:snake _assign>](&mut self, other: Self) { self.[<$trait:snake _mut>](other); }
            }
            impl $trait<fty> for Vec3 {
                type Output = Self;
                #[inline(always)]
                fn [<$trait:snake>](self, other: fty) -> Self { self.[<$trait:snake _f>](other) }
            }
            impl [<$trait Assign>]<fty> for Vec3 {
                #[inline(always)]
                fn [<$trait:snake _assign>](&mut self, other: fty) { self.[<$trait:snake _f_mut>](other); }
            }
            impl $trait<Vec3> for fty {
                type Output = Vec3;
                #[inline(always)]
                fn [<$trait:snake>](self, other: Vec3) -> Vec3 { Vec3::new(self $op other.x, self $op other.y, self $op other.z) }
            }
        }
    };
}





/***** LIBRARY *****/
/// The `Vec3` class implements a 3D vector. By default, it abstracts over double-precision floats, but this can be changed manually.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
    /// The X-coordinate / index 0.
    pub x: fty,
    /// The Y-coordinate / index 1.
    pub y: fty,
    /// The Z-coordinate / index 2.
    pub z: fty,
}

// Constructors
impl Default for Vec3 {
    #[inline]
    fn default() -> Self { Self::zeroes() }
}
impl Vec3 {
    /// Constructor for the Vec3.
    ///
    /// # Arguments
    /// - `x`: The X-coordinate for this Vec3.
    /// - `y`: The Y-coordinate for this Vec3.
    /// - `z`: The Z-coordinate for this Vec3.
    ///
    /// # Returns
    /// A new instance of Self with the given coordinates.
    #[inline]
    pub const fn new(x: fty, y: fty, z: fty) -> Self { Self { x, y, z } }

    /// Constructor for the Vec3 that initializes it to all-zeroes.
    ///
    /// # Returns
    /// A new instance of Self with only 0's in it.
    #[inline]
    pub const fn zeroes() -> Self { Self::new(0.0, 0.0, 0.0) }
}

// Custom ops
impl Vec3 {
    /// Returns a Vec3 that is the unit vector of this vector.
    ///
    /// # Returns
    /// A new Vec3 of floats that has the same direction but [length](Vec3::length()) `1`.
    #[inline]
    pub fn unit(self) -> Vec3 {
        let len: fty = self.length();
        Vec3 { x: self.x / len, y: self.y / len, z: self.z / len }
    }

    /// Computes the dot product of this with another Vec3.
    ///
    /// # Arguments
    /// - `other`: The righthand-side of the computation.
    ///
    /// # Returns
    /// A new Vec3 with the value of `self dot other`.
    #[inline]
    pub const fn dot(self, other: Self) -> fty { self.x * other.x + self.y * other.y + self.z * other.z }

    /// Computes the cross product of this with another Vec3.
    ///
    /// # Arguments
    /// - `other`: The righthand-side of the computation.
    ///
    /// # Returns
    /// A new Vec3 with the value of`self cross other`.
    #[inline]
    pub const fn cross(self, other: Self) -> Self {
        Vec3 { x: self.y * other.z - self.z * other.y, y: self.z * other.x - self.x * other.z, z: self.x * other.y - self.y * other.x }
    }



    /// Returns whether this Vec3 is _nearly_ zero.
    ///
    /// This is used to "round off" the last bit of color, and as such, only useful for
    /// floating-point numbers.
    ///
    /// # Returns
    /// True if every component of this vector is below `1e-8`, or false if any of them isn't.
    #[inline]
    pub const fn is_nearly_zero(&self) -> bool { self.x.abs() < 1e-8 && self.y.abs() < 1e-8 && self.z.abs() < 1e-8 }

    /// Computes the length of the vector.
    ///
    /// If you plan to square the length later anyway, consider using [`Vec3::length2()`] instead.
    ///
    /// # Returns
    /// The mathmatical length of this vector.
    #[inline]
    pub fn length(&self) -> fty { self.length2().sqrt() }

    /// Computes the length of the vector, but still squared.
    ///
    /// Use this is if you plan to square the length later anyway. Else, consider using
    /// [`Vec3::length()`] instead.
    ///
    /// # Returns
    /// The mathmatical length of this vector to the power of two.
    #[inline]
    pub const fn length2(&self) -> fty { self.x * self.x + self.y * self.y + self.z * self.z }
}

// Std ops
impl Vec3 {
    /// Constant evaluation of arithmetic negation.
    #[inline(always)]
    pub const fn neg(self) -> Self { Self { x: -self.x, y: -self.y, z: -self.z } }
}
impl Neg for Vec3 {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self::Output { self.neg() }
}

op_impl!(Add, +, +=);
op_impl!(Sub, -, -=);
op_impl!(Mul, *, *=);
op_impl!(Div, /, /=);

impl Index<usize> for Vec3 {
    type Output = fty;

    #[inline]
    #[track_caller]
    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            i => {
                panic!("Index '{i}' is out-of-range for Vec3");
            },
        }
    }
}
impl IndexMut<usize> for Vec3 {
    #[inline]
    #[track_caller]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            i => {
                panic!("Index '{i}' is out-of-range for Vec3");
            },
        }
    }
}

#[cfg(feature = "serde")]
impl Serialize for Vec3 {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // Start serializing it as a tuple
        let mut tup = serializer.serialize_tuple(3)?;
        tup.serialize_element(&self.x)?;
        tup.serialize_element(&self.y)?;
        tup.serialize_element(&self.z)?;
        tup.end()
    }
}
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Vec3 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        /// Visitor for a Vec3
        struct Vec3Visitor;
        impl<'de> Visitor<'de> for Vec3Visitor {
            type Value = Vec3;

            #[inline]
            fn expecting(&self, f: &mut Formatter) -> FResult { write!(f, "a 3D-vector") }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: de::SeqAccess<'de>,
            {
                // Parse three elements
                let x: fty = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
                let y: fty = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;
                let z: fty = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(2, &self))?;

                // Construct the Vec3
                Ok(Vec3 { x, y, z })
            }
        }

        // Call the visitor
        deserializer.deserialize_seq(Vec3Visitor)
    }
}
impl Display for Vec3 {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { write!(f, "({},{},{})", self.x, self.y, self.z) }
}

#[cfg(feature = "rasterizer")]
impl Vec3 {
    /// Returns this vector as a single-precision array.
    #[inline(always)]
    pub const fn as_f32(self) -> [f32; 3] { [self.x as f32, self.y as f32, self.z as f32] }
}
impl From<[fty; 3]> for Vec3 {
    #[inline]
    fn from(value: [fty; 3]) -> Self {
        let [x, y, z] = value;
        Self { x, y, z }
    }
}
