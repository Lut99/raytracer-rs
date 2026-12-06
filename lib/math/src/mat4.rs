//  MATRIX 4D.rs
//    by Lut99
//
//  Description:
//!   Implements a 4D matrix, akin to the raytracer's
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

use crate::fty;
#[cfg(feature = "rasterizer")]
use crate::interval::Interval;
#[cfg(feature = "rasterizer")]
use crate::mat3::Mat3;
#[cfg(feature = "rasterizer")]
use crate::rotation::Rad;
use crate::vec3::Vec3;
use crate::vec4::Vec4;


/***** HELPER MACROS *****/
macro_rules! op_impl {
    ($trait:ident, $op:tt) => {
        ::paste::paste! {
            impl Mat4 {
                #[doc = concat!("Constant evaluation of `", stringify!($op), "`.")]
                #[inline(always)]
                pub const fn [<$trait:snake>](self, other: Self) -> Self {
                    Self::new(self.x.[<$trait:snake>](other.x), self.y.[<$trait:snake>](other.y), self.z.[<$trait:snake>](other.z), self.w.[<$trait:snake>](other.w))
                }

                #[doc = concat!("Constant, in-place evaluation of `", stringify!($op), "`.")]
                #[inline(always)]
                pub const fn [<$trait:snake _mut>](&mut self, other: Self) -> &mut Self {
                    self.x.[<$trait:snake _mut>](other.x);
                    self.y.[<$trait:snake _mut>](other.y);
                    self.z.[<$trait:snake _mut>](other.z);
                    self.w.[<$trait:snake _mut>](other.w);
                    self
                }

                #[doc = concat!("Constant evaluation of `", stringify!($op), "` with a constant.")]
                #[inline(always)]
                pub const fn [<$trait:snake _f>](self, other: fty) -> Self { Self::new(self.x.[<$trait:snake _f>](other), self.y.[<$trait:snake _f>](other), self.z.[<$trait:snake _f>](other), self.w.[<$trait:snake _f>](other)) }

                #[doc = concat!("Constant, in-place evaluation of `", stringify!($op), "` with a constant.")]
                #[inline(always)]
                pub const fn [<$trait:snake _f_mut>](&mut self, other: fty) -> &mut Self {
                    self.x.[<$trait:snake _f_mut>](other);
                    self.y.[<$trait:snake _f_mut>](other);
                    self.z.[<$trait:snake _f_mut>](other);
                    self.w.[<$trait:snake _f_mut>](other);
                    self
                }
            }
            impl $trait<Self> for Mat4 {
                type Output = Self;
                #[inline(always)]
                fn [<$trait:snake>](self, other: Self) -> Self { self.[<$trait:snake>](other) }
            }
            impl [<$trait Assign>]<Self> for Mat4 {
                #[inline(always)]
                fn [<$trait:snake _assign>](&mut self, other: Self) { self.[<$trait:snake _mut>](other); }
            }
            impl $trait<fty> for Mat4 {
                type Output = Self;
                #[inline(always)]
                fn [<$trait:snake>](self, other: fty) -> Self { self.[<$trait:snake _f>](other) }
            }
            impl [<$trait Assign>]<fty> for Mat4 {
                #[inline(always)]
                fn [<$trait:snake _assign>](&mut self, other: fty) { self.[<$trait:snake _f_mut>](other); }
            }
            impl $trait<Mat4> for fty {
                type Output = Mat4;
                #[inline(always)]
                fn [<$trait:snake>](self, other: Mat4) -> Mat4 { Mat4::new(self $op other.x, self $op other.y, self $op other.z, self $op other.w) }
            }
        }
    };
}





/***** HELPER FUNCTIONS *****/
/// Computes the cotanges of a value.
#[cfg(feature = "rasterizer")]
fn cotan(x: fty) -> fty {
    let x2 = 2.0 * x;
    -x2.sin() / (x2.cos() - 1.0)
}





/***** LIBRARY *****/
/// A 4x4 matrix.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4 {
    /// The first row of the matrix.
    pub x: Vec4,
    /// The second row of the matrix.
    pub y: Vec4,
    /// The third row of the matrix.
    pub z: Vec4,
    /// The fourth row of the matrix.
    pub w: Vec4,
}

// Constructors
impl Default for Mat4 {
    #[inline]
    fn default() -> Self { Self::zeroes() }
}
impl Mat4 {
    /// Constructor for the Mat4.
    ///
    /// # Arguments
    /// - `x`: The first row.
    /// - `y`: The second row.
    /// - `z`: The third row.
    /// - `w`: The fourth row.
    ///
    /// # Returns
    /// A new instance of Self with the given values.
    #[inline(always)]
    pub const fn new(x: Vec4, y: Vec4, z: Vec4, w: Vec4) -> Self { Self { x, y, z, w } }

    /// Constructor for the Vec3 that initializes it to all-zeroes.
    ///
    /// # Returns
    /// A new instance of Self with only 0's in it.
    #[inline]
    pub const fn zeroes() -> Self { Self::new(Vec4::zeroes(), Vec4::zeroes(), Vec4::zeroes(), Vec4::zeroes()) }
}

// Math constructors
#[cfg(feature = "rasterizer")]
impl Mat4 {
    /// Builds a view matrix that moves & rotates the entire scene in accordance with a camera's
    /// position.
    ///
    /// # Arguments
    /// - `lookfrom`: The position where the camera is situated.
    /// - `lookat`: A position where the camera is pointed at.
    /// - `lookup`: A vector rotating the camera along the view axis.
    ///
    /// # Returns
    /// A 4D matrix that represents the current camera's position & orientation.
    pub fn view(lookfrom: Vec3, lookat: Vec3, lookup: Vec3) -> Self {
        let direct = lookat - lookfrom;
        // From: https://docs.rs/cgmath/latest/src/cgmath/matrix.rs.html#366-378
        let f = direct.unit();
        let s = f.cross(lookup).unit();
        let u = s.cross(f);
        #[cfg_attr(rustfmt, rustfmt_skip)]
        Self::new(
            Vec4::new( s.x,  s.y,  s.z, -lookfrom.dot(s)),
            Vec4::new( u.x,  u.y,  u.z, -lookfrom.dot(u)),
            Vec4::new(-f.x, -f.y, -f.z,  lookfrom.dot(f)),
            Vec4::new( 0.0,  0.0,  0.0,  1.0                 ),
        )
    }

    /// Builds a projection matrix that flattens the 3D space to 2D in accordance with a camera's
    /// properties.
    ///
    /// # Arguments
    /// - `aspect`: The aspect ratio of the camera's viewport. Given as width/height.
    /// - `vfov`: The vertical field of view, in [`Rad`]ians.
    /// - `z`: A range of any objects to render. Anything outsize of it is cut.
    ///
    /// # Returns
    /// A 4D matrix that represents the current camera's depth properties.
    pub fn proj(aspect: fty, vfov: impl Into<Rad>, z: Interval) -> Self {
        // From: https://docs.rs/cgmath/latest/src/cgmath/projection.rs.html#109-171
        let angle: Rad = vfov.into();
        let f = cotan(angle.as_fty() / 2.0);
        #[cfg_attr(rustfmt, rustfmt_skip)]
        Self::new(
            Vec4::new(f / aspect, 0.0,  0.0,                                       0.0                                            ),
            Vec4::new(0.0,        f,    0.0,                                       0.0                                            ),
            Vec4::new(0.0,        0.0,  (z.max() + z.min()) / (z.min() - z.max()), (2.0 * z.max() * z.min()) / (z.min() - z.max())),
            Vec4::new(0.0,        0.0, -1.0,                                       0.0                                            ),
        )
    }

    /// Builds a view-projection matrix that implemens a full camera.
    ///
    /// Just combines [`Mat4::view()`] and [`Mat4::proj()`].
    ///
    /// # Arguments
    /// - `aspect`: The aspect ratio of the camera's viewport. Given as width/height.
    /// - `vfov`: The vertical field of view, in [`Rad`]ians.
    /// - `z`: A range of any objects to render. Anything outsize of it is cut.
    /// - `lookfrom`: The position where the camera is situated.
    /// - `lookat`: A position where the camera is pointed at.
    /// - `lookup`: A vector rotating the camera along the view axis.
    ///
    /// # Returns
    /// A 4D matrix that represents the current cammera.
    #[inline]
    pub fn view_proj(aspect: fty, vfov: impl Into<Rad>, z: Interval, lookfrom: Vec3, lookat: Vec3, lookup: Vec3) -> Mat4 {
        Self::proj(aspect, vfov, z).matmul(Self::view(lookfrom, lookat, lookup))
    }



    /// Creates an empty, doing-nothing transformation matrix.
    ///
    /// # Returns
    /// A 4D matrix that represents the identity transformation matrix.
    #[inline(always)]
    pub const fn identity() -> Self {
        Self::new(Vec4::new(1.0, 0.0, 0.0, 0.0), Vec4::new(0.0, 1.0, 0.0, 0.0), Vec4::new(0.0, 0.0, 1.0, 0.0), Vec4::new(0.0, 0.0, 0.0, 1.0))
    }

    /// Creates a transformation matrix doing a rotational transformation around the X.
    ///
    /// # Arguments
    /// - `angle`: The angle of rotation.
    ///
    /// # Returns
    /// A 4D matrix that does rotations around the X-axis.
    #[inline(always)]
    pub fn x_rotation(angle: impl Into<Rad>) -> Self {
        let Mat3 { x, y, z } = Mat3::x_rotation(angle);
        Self::new(Vec4::from_3d(x, 0.0), Vec4::from_3d(y, 0.0), Vec4::from_3d(z, 0.0), Vec4::new(0.0, 0.0, 0.0, 1.0))
    }

    /// Creates a transformation matrix doing a rotational transformation around the Y.
    ///
    /// # Arguments
    /// - `angle`: The angle of rotation.
    ///
    /// # Returns
    /// A 4D matrix that does rotations around the Y-axis.
    #[inline(always)]
    pub fn y_rotation(angle: impl Into<Rad>) -> Self {
        let Mat3 { x, y, z } = Mat3::y_rotation(angle);
        Self::new(Vec4::from_3d(x, 0.0), Vec4::from_3d(y, 0.0), Vec4::from_3d(z, 0.0), Vec4::new(0.0, 0.0, 0.0, 1.0))
    }

    /// Creates a transformation matrix doing a rotational transformation around the Z.
    ///
    /// # Arguments
    /// - `angle`: The angle of rotation.
    ///
    /// # Returns
    /// A 4D matrix that does rotations around the Z-axis.
    #[inline(always)]
    pub fn z_rotation(angle: impl Into<Rad>) -> Self {
        let Mat3 { x, y, z } = Mat3::z_rotation(angle);
        Self::new(Vec4::from_3d(x, 0.0), Vec4::from_3d(y, 0.0), Vec4::from_3d(z, 0.0), Vec4::new(0.0, 0.0, 0.0, 1.0))
    }

    /// Creates a transformation matrix doing a translation.
    ///
    /// # Arguments
    /// - `offset`: The offset over three axes.
    ///
    /// # Returns
    /// A 4D matrix that does a translation of `offset`.
    #[inline(always)]
    pub const fn translation(pos: Vec3) -> Self {
        // See <https://codesignal.com/learn/courses/3d-worlds-and-matrix-transformations/lessons/translation-and-rotation-matrices>
        let mut id = Self::identity();
        id.x.w = pos.x;
        id.y.w = pos.y;
        id.z.w = pos.z;
        id
    }
}

// Custom ops
impl Mat4 {
    /// Transposes the matrix.
    ///
    /// # Returns
    /// A new Mat4 with the value of `self` but transposed.
    #[inline(always)]
    pub const fn transpose(self) -> Self {
        let mut res = self;
        res.transpose_mut();
        res
    }

    /// Transposes the matrix in-place.
    ///
    /// # Returns
    /// A new Mat4 with the value of `self` but transposed.
    #[inline]
    pub const fn transpose_mut(&mut self) {
        std::mem::swap(&mut self.x.y, &mut self.y.x);
        std::mem::swap(&mut self.x.z, &mut self.z.x);
        std::mem::swap(&mut self.x.w, &mut self.w.x);
        std::mem::swap(&mut self.y.z, &mut self.z.y);
        std::mem::swap(&mut self.y.w, &mut self.w.y);
        std::mem::swap(&mut self.z.w, &mut self.w.z);
    }

    /// Does matrix multiplication with a vector.
    ///
    /// # Arguments
    /// - `other`: The righthand-side of the computation.
    ///
    /// # Returns
    /// A new Vec3 with the value of `self matmul other`.
    #[inline]
    pub fn vecmul(self, other: Vec4) -> Vec4 {
        let mut res = Vec4::zeroes();
        res.x = self.x.x * other.x + self.x.y * other.y + self.x.z * other.z + self.x.w * other.w;
        res.y = self.y.x * other.x + self.y.y * other.y + self.y.z * other.z + self.y.w * other.w;
        res.z = self.z.x * other.x + self.z.y * other.y + self.z.z * other.z + self.z.w * other.w;
        res.w = self.w.x * other.x + self.w.y * other.y + self.w.z * other.z + self.w.w * other.w;
        res
    }

    /// Does matrix multiplication.
    ///
    /// # Arguments
    /// - `other`: The righthand-side of the computation.
    ///
    /// # Returns
    /// A new Mat4 with the value of `self matmul other`.
    #[inline]
    pub fn matmul(self, other: Self) -> Self {
        let mut res = Self::zeroes();
        res.x.x += self.x.x * other.x.x + self.x.y * other.y.x + self.x.z * other.z.x + self.x.w * other.w.x;
        res.x.y += self.x.x * other.x.y + self.x.y * other.y.y + self.x.z * other.z.y + self.x.w * other.w.y;
        res.x.z += self.x.x * other.x.z + self.x.y * other.y.z + self.x.z * other.z.z + self.x.w * other.w.z;
        res.x.w += self.x.x * other.x.w + self.x.y * other.y.w + self.x.z * other.z.w + self.x.w * other.w.w;
        res.y.x += self.y.x * other.x.x + self.y.y * other.y.x + self.y.z * other.z.x + self.y.w * other.w.x;
        res.y.y += self.y.x * other.x.y + self.y.y * other.y.y + self.y.z * other.z.y + self.y.w * other.w.y;
        res.y.z += self.y.x * other.x.z + self.y.y * other.y.z + self.y.z * other.z.z + self.y.w * other.w.z;
        res.y.w += self.y.x * other.x.w + self.y.y * other.y.w + self.y.z * other.z.w + self.y.w * other.w.w;
        res.z.x += self.z.x * other.x.x + self.z.y * other.y.x + self.z.z * other.z.x + self.z.w * other.w.x;
        res.z.y += self.z.x * other.x.y + self.z.y * other.y.y + self.z.z * other.z.y + self.z.w * other.w.y;
        res.z.z += self.z.x * other.x.z + self.z.y * other.y.z + self.z.z * other.z.z + self.z.w * other.w.z;
        res.z.w += self.z.x * other.x.w + self.z.y * other.y.w + self.z.z * other.z.w + self.z.w * other.w.w;
        res.w.x += self.w.x * other.x.x + self.w.y * other.y.x + self.w.z * other.z.x + self.w.w * other.w.x;
        res.w.y += self.w.x * other.x.y + self.w.y * other.y.y + self.w.z * other.z.y + self.w.w * other.w.y;
        res.w.z += self.w.x * other.x.z + self.w.y * other.y.z + self.w.z * other.z.z + self.w.w * other.w.z;
        res.w.w += self.w.x * other.x.w + self.w.y * other.y.w + self.w.z * other.z.w + self.w.w * other.w.w;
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
    pub const fn is_nearly_zero(&self) -> bool {
        self.x.is_nearly_zero() && self.y.is_nearly_zero() && self.z.is_nearly_zero() && self.w.is_nearly_zero()
    }
}

// Std ops
impl Mat4 {
    /// Constant evaluation of arithmetic negation.
    #[inline(always)]
    pub const fn neg(self) -> Self { Self::new(self.x.neg(), self.y.neg(), self.z.neg(), self.w.neg()) }
}
impl Neg for Mat4 {
    type Output = Self;

    #[inline(always)]
    fn neg(self) -> Self::Output { self.neg() }
}

op_impl!(Add, +);
op_impl!(Sub, -);
op_impl!(Mul, *);
op_impl!(Div, /);

impl Index<usize> for Mat4 {
    type Output = Vec4;

    #[inline]
    #[track_caller]
    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            3 => &self.w,
            i => {
                panic!("Index '{i}' is out-of-range for Mat4");
            },
        }
    }
}
impl IndexMut<usize> for Mat4 {
    #[inline]
    #[track_caller]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        match index {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            3 => &mut self.w,
            i => {
                panic!("Index '{i}' is out-of-range for Mat4");
            },
        }
    }
}

// Formatting
#[cfg(feature = "serde")]
impl Serialize for Mat4 {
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
impl<'de> Deserialize<'de> for Mat4 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        /// Visitor for a Mat4
        struct Mat4Visitor;
        impl<'de> Visitor<'de> for Mat4Visitor {
            type Value = Mat4;

            #[inline]
            fn expecting(&self, f: &mut Formatter) -> FResult { write!(f, "a 4D-vector") }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: de::SeqAccess<'de>,
            {
                // Parse four rows
                let x: Vec4 = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
                let y: Vec4 = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;
                let z: Vec4 = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(2, &self))?;
                let w: Vec4 = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(3, &self))?;

                // Construct the Mat4
                Ok(Mat4 { x, y, z, w })
            }
        }

        // Call the visitor
        deserializer.deserialize_seq(Mat4Visitor)
    }
}
impl Display for Mat4 {
    #[inline]
    fn fmt(&self, f: &mut Formatter<'_>) -> FResult { write!(f, "({},{},{},{})", self.x, self.y, self.z, self.w) }
}

// Conversion
#[cfg(feature = "rasterizer")]
impl Mat4 {
    /// Returns this matrix as a single-precision matrix.
    #[inline(always)]
    pub const fn as_f32(self) -> [[f32; 4]; 4] {
        [
            [self.x.x as f32, self.x.y as f32, self.x.z as f32, self.x.w as f32],
            [self.y.x as f32, self.y.y as f32, self.y.z as f32, self.y.w as f32],
            [self.z.x as f32, self.z.y as f32, self.z.z as f32, self.z.w as f32],
            [self.w.x as f32, self.w.y as f32, self.w.z as f32, self.w.w as f32],
        ]
    }
}
impl From<[[fty; 4]; 4]> for Mat4 {
    #[inline]
    fn from(value: [[fty; 4]; 4]) -> Self {
        let [x, y, z, w] = value;
        Self::new(x.into(), y.into(), z.into(), w.into())
    }
}





#[cfg(test)]
mod tests {
    use super::*;


    #[cfg(feature = "rasterizer")]
    mod compat {
        use cgmath::{Matrix4, Point3, Vector3, Vector4};

        use super::*;


        /***** HELPER FUNCTIONS *****/
        #[inline]
        pub const fn mat4_to_matrix4(mat: Mat4) -> Matrix4<fty> {
            Matrix4 {
                x: Vector4 { x: mat.x.x, y: mat.y.x, z: mat.z.x, w: mat.w.x },
                y: Vector4 { x: mat.x.y, y: mat.y.y, z: mat.z.y, w: mat.w.y },
                z: Vector4 { x: mat.x.z, y: mat.y.z, z: mat.z.z, w: mat.w.z },
                w: Vector4 { x: mat.x.w, y: mat.y.w, z: mat.z.w, w: mat.w.w },
            }
        }

        #[inline]
        pub const fn vec3_to_point3(vec: Vec3) -> Point3<fty> { Point3 { x: vec.x, y: vec.y, z: vec.z } }

        #[inline]
        pub const fn vec3_to_vector3(vec: Vec3) -> Vector3<fty> { Vector3 { x: vec.x, y: vec.y, z: vec.z } }



        #[inline]
        pub fn round_matrix4<const DECIMALS: i32>(mat: &mut Matrix4<fty>) {
            let decimals: fty = (10.0 as fty).powi(DECIMALS);
            for y in 0..4 {
                for x in 0..4 {
                    mat[y][x] = (decimals * mat[y][x]).round() / decimals;
                }
            }
        }
    }


    #[cfg(feature = "rasterizer")]
    #[test]
    fn test_mat4_view_proj() {
        let aspect = 637.0 / 984.0;
        let vfov = 45.0;
        let z = Interval::new(0.1, 100.0);
        let lookfrom = Vec3::new(0.0, 1.0, 2.0);
        let lookat = Vec3::new(0.0, 0.0, 0.0);
        let lookup = Vec3::new(0.0, 1.0, 0.0);

        let mut cgm = cgmath::perspective(cgmath::Deg(vfov), aspect, z.min(), z.max())
            * cgmath::Matrix4::look_at_rh(compat::vec3_to_point3(lookfrom), compat::vec3_to_point3(lookat), compat::vec3_to_vector3(lookup));

        let mut view_proj = compat::mat4_to_matrix4(Mat4::view_proj(aspect, crate::rotation::Deg::new(vfov), z, lookfrom, lookat, lookup));
        compat::round_matrix4::<10>(&mut view_proj);
        compat::round_matrix4::<10>(&mut cgm);

        assert_eq!(view_proj, cgm);
    }

    #[cfg(feature = "rasterizer")]
    #[test]
    fn test_mat4_view() {
        let lookfrom = Vec3::new(0.0, 1.0, 2.0);
        let lookat = Vec3::new(0.0, 0.0, 0.0);
        let lookup = Vec3::new(0.0, 1.0, 0.0);

        let view = Mat4::view(lookfrom, lookat, lookup);
        let cgm = cgmath::Matrix4::look_at_rh(compat::vec3_to_point3(lookfrom), compat::vec3_to_point3(lookat), compat::vec3_to_vector3(lookup));

        assert_eq!(compat::mat4_to_matrix4(view), cgm);
    }

    #[cfg(feature = "rasterizer")]
    #[test]
    fn test_mat4_proj() {
        let aspect = 16.0 / 9.0;
        let vfov = 45.0;
        let z = Interval::new(0.1, 100.0);

        let proj = Mat4::proj(aspect, crate::rotation::Deg::new(vfov), z);
        let mut cgm = cgmath::perspective(cgmath::Deg(vfov), aspect, z.min(), z.max());

        // Funny ~ the Camera seems to compute in a slightly higher significance than cgmath(?)
        // Anyway, the matrices seem correct except for this. Let's test by rounding down the
        // numbers a bit.
        let mut proj = compat::mat4_to_matrix4(proj);
        compat::round_matrix4::<10>(&mut proj);
        compat::round_matrix4::<10>(&mut cgm);

        assert_eq!(proj, cgm);
    }


    #[test]
    fn test_mat4_transpose() {
        let mat = Mat4::new(
            Vec4::new(1.0, 2.0, 3.0, 4.0),
            Vec4::new(5.0, 6.0, 7.0, 8.0),
            Vec4::new(9.0, 10.0, 11.0, 12.0),
            Vec4::new(13.0, 14.0, 15.0, 16.0),
        );
        assert_eq!(
            mat.transpose(),
            Mat4::new(
                Vec4::new(1.0, 5.0, 9.0, 13.0),
                Vec4::new(2.0, 6.0, 10.0, 14.0),
                Vec4::new(3.0, 7.0, 11.0, 15.0),
                Vec4::new(4.0, 8.0, 12.0, 16.0),
            )
        );
    }

    #[test]
    fn test_mat4_matmul() {
        let mat = Mat4::new(
            Vec4::new(1.0, 2.0, 3.0, 4.0),
            Vec4::new(5.0, 6.0, 7.0, 8.0),
            Vec4::new(9.0, 10.0, 11.0, 12.0),
            Vec4::new(13.0, 14.0, 15.0, 16.0),
        );
        assert_eq!(
            mat.matmul(mat),
            Mat4::new(
                Vec4::new(90.0, 100.0, 110.0, 120.0),
                Vec4::new(202.0, 228.0, 254.0, 280.0),
                Vec4::new(314.0, 356.0, 398.0, 440.0),
                Vec4::new(426.0, 484.0, 542.0, 600.0),
            )
        );
    }
}
