//  MATRIX 3D.rs
//    by Lut99
//
//  Description:
//!   Implements a 3D matrix, akin to the raytracer's
//!   [`Vec3`](super::Vec3).
//

use std::fmt::{Display, Formatter, Result as FResult};
use std::ops::{Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign};

#[cfg(feature = "serde")]
use serde::de::{self, Visitor};
#[cfg(feature = "serde")]
use serde::ser::SerializeTuple as _;
#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[cfg(feature = "rasterizer")]
use crate::Rad;
use crate::fty;
use crate::vec3::Vec3;


/***** HELPER MACROS *****/
macro_rules! op_impl {
    ($trait:ident, $op:tt) => {
        ::paste::paste! {
            impl Mat3 {
                #[doc = concat!("Constant evaluation of `", stringify!($op), "`.")]
                #[inline(always)]
                pub const fn [<$trait:snake>](self, other: Self) -> Self {
                    Self::new(self.x.[<$trait:snake>](other.x), self.y.[<$trait:snake>](other.y), self.z.[<$trait:snake>](other.z))
                }

                #[doc = concat!("Constant, in-place evaluation of `", stringify!($op), "`.")]
                #[inline(always)]
                pub const fn [<$trait:snake _mut>](&mut self, other: Self) -> &mut Self {
                    self.x.[<$trait:snake _mut>](other.x);
                    self.y.[<$trait:snake _mut>](other.y);
                    self.z.[<$trait:snake _mut>](other.z);
                    self
                }

                #[doc = concat!("Constant evaluation of `", stringify!($op), "` with a constant.")]
                #[inline(always)]
                pub const fn [<$trait:snake _f>](self, other: fty) -> Self { Self::new(self.x.[<$trait:snake _f>](other), self.y.[<$trait:snake _f>](other), self.z.[<$trait:snake _f>](other)) }

                #[doc = concat!("Constant, in-place evaluation of `", stringify!($op), "` with a constant.")]
                #[inline(always)]
                pub const fn [<$trait:snake _f_mut>](&mut self, other: fty) -> &mut Self {
                    self.x.[<$trait:snake _f_mut>](other);
                    self.y.[<$trait:snake _f_mut>](other);
                    self.z.[<$trait:snake _f_mut>](other);
                    self
                }
            }
            impl $trait<Self> for Mat3 {
                type Output = Self;
                #[inline(always)]
                fn [<$trait:snake>](self, other: Self) -> Self { self.[<$trait:snake>](other) }
            }
            impl [<$trait Assign>]<Self> for Mat3 {
                #[inline(always)]
                fn [<$trait:snake _assign>](&mut self, other: Self) { self.[<$trait:snake _mut>](other); }
            }
            impl $trait<fty> for Mat3 {
                type Output = Self;
                #[inline(always)]
                fn [<$trait:snake>](self, other: fty) -> Self { self.[<$trait:snake _f>](other) }
            }
            impl [<$trait Assign>]<fty> for Mat3 {
                #[inline(always)]
                fn [<$trait:snake _assign>](&mut self, other: fty) { self.[<$trait:snake _f_mut>](other); }
            }
            impl $trait<Mat3> for fty {
                type Output = Mat3;
                #[inline(always)]
                fn [<$trait:snake>](self, other: Mat3) -> Mat3 { Mat3::new(self $op other.x, self $op other.y, self $op other.z) }
            }
        }
    };
}





/***** LIBRARY *****/
/// A 4x4 matrix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    /// The first row of the matrix.
    pub x: Vec3,
    /// The second row of the matrix.
    pub y: Vec3,
    /// The third row of the matrix.
    pub z: Vec3,
}

// Constructors
impl Default for Mat3 {
    #[inline]
    fn default() -> Self { Self::zeroes() }
}
impl Mat3 {
    /// Constructor for the Mat3.
    ///
    /// # Arguments
    /// - `x`: The first row.
    /// - `y`: The second row.
    /// - `z`: The third row.
    ///
    /// # Returns
    /// A new instance of Self with the given values.
    #[inline(always)]
    pub const fn new(x: Vec3, y: Vec3, z: Vec3) -> Self { Self { x, y, z } }

    /// Constructor for the Mat3 that initializes it to all-zeroes.
    ///
    /// # Returns
    /// A new instance of Self with only 0's in it.
    #[inline]
    pub const fn zeroes() -> Self { Self::new(Vec3::zeroes(), Vec3::zeroes(), Vec3::zeroes()) }
}

// Math constructors
#[cfg(feature = "rasterizer")]
impl Mat3 {
    /// Returns a rotational matrix around the X-axis.
    ///
    /// # Arguments
    /// - `angle`: The amount of rotation.
    #[inline(always)]
    pub fn x_axis_rotation(angle: impl Into<Rad>) -> Self {
        // From: <https://en.wikipedia.org/wiki/Rotation_matrix>
        let angle = angle.into().as_fty();
        let (cos_theta, sin_theta) = (angle.cos(), angle.sin());
        Self::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, cos_theta, -sin_theta), Vec3::new(0.0, sin_theta, cos_theta))
    }

    /// Returns a rotational matrix around the Y-axis.
    ///
    /// # Arguments
    /// - `angle`: The amount of rotation.
    #[inline(always)]
    pub fn y_axis_rotation(angle: impl Into<Rad>) -> Self {
        // From: <https://en.wikipedia.org/wiki/Rotation_matrix>
        let angle = angle.into().as_fty();
        let (cos_theta, sin_theta) = (angle.cos(), angle.sin());
        Self::new(Vec3::new(cos_theta, 0.0, sin_theta), Vec3::new(0.0, 1.0, 0.0), Vec3::new(-sin_theta, 0.0, cos_theta))
    }

    /// Returns a rotational matrix around the Z-axis.
    ///
    /// # Arguments
    /// - `angle`: The amount of rotation.
    #[inline(always)]
    pub fn z_axis_rotation(angle: impl Into<Rad>) -> Self {
        // From: <https://en.wikipedia.org/wiki/Rotation_matrix>
        let angle = angle.into().as_fty();
        let (cos_theta, sin_theta) = (angle.cos(), angle.sin());
        Self::new(Vec3::new(cos_theta, -sin_theta, 0.0), Vec3::new(sin_theta, cos_theta, 0.0), Vec3::new(0.0, 0.0, 1.0))
    }

    /// Returns a rotational matrix around an arbitrary axis.
    ///
    /// # Arguments
    /// - `angle`: The amount of rotation.
    /// - `axis`: Some axis to rotate around.
    #[inline(always)]
    pub fn axis_rotation(angle: impl Into<Rad>, axis: Vec3) -> Self {
        // From: <https://en.wikipedia.org/wiki/Rotation_matrix>
        let angle = angle.into().as_fty();
        let (cos_theta, sin_theta) = (angle.cos(), angle.sin());
        let one_cos_theta = 1.0 - cos_theta;
        Self::new(
            Vec3::new(
                axis.x * axis.x * one_cos_theta + cos_theta,
                axis.x * axis.y * one_cos_theta - axis.z * sin_theta,
                axis.x * axis.z * one_cos_theta + axis.y * sin_theta,
            ),
            Vec3::new(
                axis.x * axis.y * one_cos_theta + axis.z * sin_theta,
                axis.y * axis.y * one_cos_theta + cos_theta,
                axis.y * axis.z * one_cos_theta - axis.x * sin_theta,
            ),
            Vec3::new(
                axis.x * axis.z * one_cos_theta - axis.y * sin_theta,
                axis.y * axis.z * one_cos_theta * axis.z * sin_theta,
                axis.z * axis.z * one_cos_theta + cos_theta,
            ),
        )
    }
}

// Custom ops
impl Mat3 {
    /// Transposes the matrix.
    ///
    /// # Returns
    /// A new Mat3 with the value of `self` but transposed.
    #[inline(always)]
    pub const fn transpose(self) -> Self {
        let mut res = self;
        res.transpose_mut();
        res
    }

    /// Transposes the matrix in-place.
    ///
    /// # Returns
    /// A new Mat3 with the value of `self` but transposed.
    #[inline]
    pub const fn transpose_mut(&mut self) {
        std::mem::swap(&mut self.x.y, &mut self.y.x);
        std::mem::swap(&mut self.x.z, &mut self.z.x);
        std::mem::swap(&mut self.y.z, &mut self.z.y);
    }

    /// Does matrix multiplication with a vector.
    ///
    /// # Arguments
    /// - `other`: The righthand-side of the computation.
    ///
    /// # Returns
    /// A new Vec3 with the value of `self matmul other`.
    #[inline]
    pub fn vecmul(self, other: Vec3) -> Vec3 {
        let mut res = Vec3::zeroes();
        res.x = self.x.x * other.x + self.x.y * other.y + self.x.z * other.z;
        res.y = self.y.x * other.x + self.y.y * other.y + self.y.z * other.z;
        res.z = self.z.x * other.x + self.z.y * other.y + self.z.z * other.z;
        res
    }

    /// Does matrix multiplication.
    ///
    /// # Arguments
    /// - `other`: The righthand-side of the computation.
    ///
    /// # Returns
    /// A new Mat3 with the value of `self matmul other`.
    #[inline]
    pub fn matmul(self, other: Self) -> Self {
        let mut res = Self::zeroes();
        res.x.x += self.x.x * other.x.x + self.x.y * other.y.x + self.x.z * other.z.x;
        res.x.y += self.x.x * other.x.y + self.x.y * other.y.y + self.x.z * other.z.y;
        res.x.z += self.x.x * other.x.z + self.x.y * other.y.z + self.x.z * other.z.z;
        res.y.x += self.y.x * other.x.x + self.y.y * other.y.x + self.y.z * other.z.x;
        res.y.y += self.y.x * other.x.y + self.y.y * other.y.y + self.y.z * other.z.y;
        res.y.z += self.y.x * other.x.z + self.y.y * other.y.z + self.y.z * other.z.z;
        res.z.x += self.z.x * other.x.x + self.z.y * other.y.x + self.z.z * other.z.x;
        res.z.y += self.z.x * other.x.y + self.z.y * other.y.y + self.z.z * other.z.y;
        res.z.z += self.z.x * other.x.z + self.z.y * other.y.z + self.z.z * other.z.z;
        res
    }



    /// Returns whether this Vec3 is _nearly_ zero.
    ///
    /// This is used to "round off" the last bit of color, and as such, only useful for
    /// floating-point numbers.
    ///
    /// # Returns
    /// True if every component of this vector is below `1e-8`, or false if any of them isn't.
    #[inline]
    pub const fn is_nearly_zero(&self) -> bool { self.x.is_nearly_zero() && self.y.is_nearly_zero() && self.z.is_nearly_zero() }
}

// Std ops
impl Mat3 {
    /// Constant evaluation of arithmetic negation.
    #[inline(always)]
    pub const fn neg(self) -> Self { Self::new(self.x.neg(), self.y.neg(), self.z.neg()) }
}
impl Neg for Mat3 {
    type Output = Self;

    #[inline(always)]
    fn neg(self) -> Self::Output { self.neg() }
}

op_impl!(Add, +);
op_impl!(Sub, -);
op_impl!(Mul, *);
op_impl!(Div, /);

impl Index<usize> for Mat3 {
    type Output = Vec3;

    #[inline]
    #[track_caller]
    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            i => {
                panic!("Index '{i}' is out-of-range for Mat3");
            },
        }
    }
}
impl IndexMut<usize> for Mat3 {
    #[inline]
    #[track_caller]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            i => {
                panic!("Index '{i}' is out-of-range for Mat3");
            },
        }
    }
}

// Formatting
#[cfg(feature = "serde")]
impl Serialize for Mat3 {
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
impl<'de> Deserialize<'de> for Mat3 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        /// Visitor for a Mat3
        struct Mat3Visitor;
        impl<'de> Visitor<'de> for Mat3Visitor {
            type Value = Mat3;

            #[inline]
            fn expecting(&self, f: &mut Formatter) -> FResult { write!(f, "a 4D-vector") }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: de::SeqAccess<'de>,
            {
                // Parse four rows
                let x: Vec3 = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
                let y: Vec3 = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;
                let z: Vec3 = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(2, &self))?;

                // Construct the Mat3
                Ok(Mat3 { x, y, z })
            }
        }

        // Call the visitor
        deserializer.deserialize_seq(Mat3Visitor)
    }
}
impl Display for Mat3 {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { write!(f, "({},{},{})", self.x, self.y, self.z) }
}

// Conversion
#[cfg(feature = "rasterizer")]
impl Mat3 {
    /// Returns this matrix as a single-precision matrix.
    #[inline(always)]
    pub const fn as_f32(self) -> [[f32; 3]; 3] {
        [[self.x.x as f32, self.x.y as f32, self.x.z as f32], [self.y.x as f32, self.y.y as f32, self.y.z as f32], [
            self.z.x as f32,
            self.z.y as f32,
            self.z.z as f32,
        ]]
    }
}
impl From<[[fty; 3]; 3]> for Mat3 {
    #[inline]
    fn from(value: [[fty; 3]; 3]) -> Self {
        let [x, y, z] = value;
        Self::new(x.into(), y.into(), z.into())
    }
}





#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mat3_transpose() {
        let mat = Mat3::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 5.0, 6.0), Vec3::new(7.0, 8.0, 9.0));
        assert_eq!(mat.transpose(), Mat3::new(Vec3::new(1.0, 4.0, 7.0), Vec3::new(2.0, 5.0, 8.0), Vec3::new(3.0, 6.0, 9.0)));
    }

    #[test]
    fn test_mat3_matmul() {
        let mat = Mat3::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 5.0, 6.0), Vec3::new(7.0, 8.0, 9.0));
        assert_eq!(mat.matmul(mat), Mat3::new(Vec3::new(30.0, 36.0, 42.0), Vec3::new(66.0, 81.0, 96.0), Vec3::new(102.0, 126.0, 150.0),));
    }
}
