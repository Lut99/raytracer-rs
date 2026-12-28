//  VECTOR 4D.rs
//    by Lut99
//
//  Description:
//!   Implements the [`Vec4`] class (and related) that we can use for 3D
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
use crate::vec3::Vec3;


/***** HELPER MACROS *****/
macro_rules! op_impl {
    ($trait:ident, $op:tt, $op_mut:tt) => {
        ::paste::paste! {
            impl Vec4 {
                #[doc = concat!("Constant evaluation of `", stringify!($op), "`.")]
                #[inline(always)]
                pub const fn [<$trait:snake>](self, other: Self) -> Self { Self::new(self.x $op other.x, self.y $op other.y, self.z $op other.z, self.w $op other.w) }

                #[doc = concat!("Constant, in-place evaluation of `", stringify!($op), "`.")]
                #[inline(always)]
                pub const fn [<$trait:snake _mut>](&mut self, other: Self) -> &mut Self {
                    self.x $op_mut other.x;
                    self.y $op_mut other.y;
                    self.z $op_mut other.z;
                    self.w $op_mut other.w;
                    self
                }

                #[doc = concat!("Constant evaluation of `", stringify!($op), "` with a constant.")]
                #[inline(always)]
                pub const fn [<$trait:snake _f>](self, other: fty) -> Self { Self::new(self.x $op other, self.y $op other, self.z $op other, self.w $op other) }

                #[doc = concat!("Constant, in-place evaluation of `", stringify!($op), "` with a constant.")]
                #[inline(always)]
                pub const fn [<$trait:snake _f_mut>](&mut self, other: fty) -> &mut Self {
                    self.x $op_mut other;
                    self.y $op_mut other;
                    self.z $op_mut other;
                    self.w $op_mut other;
                    self
                }
            }
            impl $trait<Self> for Vec4 {
                type Output = Self;
                #[inline(always)]
                fn [<$trait:snake>](self, other: Self) -> Self { self.[<$trait:snake>](other) }
            }
            impl [<$trait Assign>]<Self> for Vec4 {
                #[inline(always)]
                fn [<$trait:snake _assign>](&mut self, other: Self) { self.[<$trait:snake _mut>](other); }
            }
            impl $trait<fty> for Vec4 {
                type Output = Self;
                #[inline(always)]
                fn [<$trait:snake>](self, other: fty) -> Self { self.[<$trait:snake _f>](other) }
            }
            impl [<$trait Assign>]<fty> for Vec4 {
                #[inline(always)]
                fn [<$trait:snake _assign>](&mut self, other: fty) { self.[<$trait:snake _f_mut>](other); }
            }
            impl $trait<Vec4> for fty {
                type Output = Vec4;
                #[inline(always)]
                fn [<$trait:snake>](self, other: Vec4) -> Vec4 { Vec4::new(self $op other.x, self $op other.y, self $op other.z, self $op other.w) }
            }
        }
    };
}





/***** LIBRARY *****/
/// The `Vec4` class implements a 3D vector. By default, it abstracts over double-precision floats, but this can be changed manually.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec4 {
    /// The X-coordinate / index 0.
    pub x: fty,
    /// The Y-coordinate / index 1.
    pub y: fty,
    /// The Z-coordinate / index 2.
    pub z: fty,
    /// The W-coordinate / index 3.
    pub w: fty,
}

// Constructors
impl Default for Vec4 {
    #[inline]
    fn default() -> Self { Self::zeroes() }
}
impl Vec4 {
    /// Constructor for the Vec4.
    ///
    /// # Arguments
    /// - `x`: The X-coordinate for this Vec4.
    /// - `y`: The Y-coordinate for this Vec4.
    /// - `z`: The Z-coordinate for this Vec4.
    /// - `w`: The W-coordinate for this Vec4.
    ///
    /// # Returns
    /// A new instance of Self with the given coordinates.
    #[inline]
    pub const fn new(x: fty, y: fty, z: fty, w: fty) -> Self { Self { x, y, z, w } }

    /// Constructor for the Vec4 that initializes it to all-zeroes.
    ///
    /// # Returns
    /// A new instance of Self with only 0's in it.
    #[inline]
    pub const fn zeroes() -> Self { Self::new(0.0, 0.0, 0.0, 0.0) }

    /// Constructor for the Vec4 that initializes it from a 3D-vector with an additional dimension.
    ///
    /// # Arguments
    /// - `v`: The [`Vec3`] to use for the xyz-coordinates.
    /// - `w`: The W-coordinate for this Vec4.
    ///
    /// # Returns
    /// A new instance of Self with the given coordinates.
    #[inline]
    pub const fn from_3d(v: Vec3, w: fty) -> Self { Self::new(v.x, v.y, v.z, w) }
}

// Custom ops
impl Vec4 {
    /// Returns the first three coordinates of this Vec4.
    #[inline(always)]
    pub const fn slice_3d(self) -> Vec3 { Vec3::new(self.x, self.y, self.z) }

    /// Returns a Vec4 that is the unit vector of this vector.
    ///
    /// # Returns
    /// A new Vec4 of floats that has the same direction but [length](Vec4::length()) `1`.
    #[inline]
    pub fn unit(self) -> Vec4 {
        let len: fty = self.length();
        Vec4 { x: self.x / len, y: self.y / len, z: self.z / len, w: self.w / len }
    }

    /// Computes the dot product of this with another Vec4.
    ///
    /// # Arguments
    /// - `other`: The righthand-side of the computation.
    ///
    /// # Returns
    /// A new Vec4 with the value of `self dot other`.
    #[inline]
    pub const fn dot(self, other: Self) -> fty { self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w }



    /// Returns whether this Vec4 is _nearly_ zero.
    ///
    /// This is used to "round off" the last bit of color, and as such, only useful for
    /// floating-point numbers.
    ///
    /// # Returns
    /// True if every component of this vector is below `1e-8`, or false if any of them isn't.
    #[inline]
    pub const fn is_nearly_zero(&self) -> bool { self.x.abs() < 1e-8 && self.y.abs() < 1e-8 && self.z.abs() < 1e-8 && self.w.abs() < 1e-8 }

    /// Computes the length of the vector.
    ///
    /// If you plan to square the length later anyway, consider using [`Vec4::length2()`] instead.
    ///
    /// # Returns
    /// The mathmatical length of this vector.
    #[inline]
    pub fn length(&self) -> fty { self.length2().sqrt() }

    /// Computes the length of the vector, but still squared.
    ///
    /// Use this is if you plan to square the length later anyway. Else, consider using
    /// [`Vec4::length()`] instead.
    ///
    /// # Returns
    /// The mathmatical length of this vector to the power of two.
    #[inline]
    pub const fn length2(&self) -> fty { self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w }
}

// Std ops
impl Vec4 {
    /// Constant evaluation of arithmetic negation.
    #[inline(always)]
    pub const fn neg(self) -> Self { Self { x: -self.x, y: -self.y, z: -self.z, w: -self.w } }
}
impl Neg for Vec4 {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self::Output { self.neg() }
}

op_impl!(Add, +, +=);
op_impl!(Sub, -, -=);
op_impl!(Mul, *, *=);
op_impl!(Div, /, /=);

impl Index<usize> for Vec4 {
    type Output = fty;

    #[inline]
    #[track_caller]
    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            3 => &self.w,
            i => {
                panic!("Index '{i}' is out-of-range for Vec4");
            },
        }
    }
}
impl IndexMut<usize> for Vec4 {
    #[inline]
    #[track_caller]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            3 => &mut self.w,
            i => {
                panic!("Index '{i}' is out-of-range for Vec4");
            },
        }
    }
}

#[cfg(feature = "serde")]
impl Serialize for Vec4 {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // Start serializing it as a tuple
        let mut tup = serializer.serialize_tuple(4)?;
        tup.serialize_element(&self.x)?;
        tup.serialize_element(&self.y)?;
        tup.serialize_element(&self.z)?;
        tup.serialize_element(&self.w)?;
        tup.end()
    }
}
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Vec4 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        /// Visitor for a Vec4
        struct Vec4Visitor;
        impl<'de> Visitor<'de> for Vec4Visitor {
            type Value = Vec4;

            #[inline]
            fn expecting(&self, f: &mut Formatter) -> FResult { write!(f, "a 4D-vector") }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: de::SeqAccess<'de>,
            {
                // Parse three elements
                let x: fty = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
                let y: fty = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;
                let z: fty = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(2, &self))?;
                let w: fty = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(3, &self))?;

                // Construct the Vec4
                Ok(Vec4 { x, y, z, w })
            }
        }

        // Call the visitor
        deserializer.deserialize_seq(Vec4Visitor)
    }
}
impl Display for Vec4 {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { write!(f, "({},{},{},{})", self.x, self.y, self.z, self.w) }
}

#[cfg(feature = "rasterizer")]
impl Vec4 {
    /// Returns this vector as a single-precision array.
    #[inline(always)]
    pub const fn as_f32(self) -> [f32; 4] { [self.x as f32, self.y as f32, self.z as f32, self.w as f32] }
}
impl From<[fty; 4]> for Vec4 {
    #[inline]
    fn from(value: [fty; 4]) -> Self {
        let [x, y, z, w] = value;
        Self { x, y, z, w }
    }
}
