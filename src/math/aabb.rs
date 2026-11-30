//  AABB.rs
//    by Lut99
//
//  Created:
//    30 Apr 2023, 11:49:29
//  Last edited:
//    30 Apr 2023, 12:28:06
//  Auto updated?
//    Yes
//
//  Description:
//!   Defines an Axis-Aligned Bounding Box ([`AABB`]) that we can use to
//!   cheaply pre-check if we have to do the expensive hit computations
//!   for a given object or a group of objects.
//

use std::fmt::{Formatter, Result as FResult};

use math::{Interval, Vec3};
use serde::{Deserialize, Serialize, de};

use super::fty;
use super::ray::Ray;
use crate::specifications::objects::pdf::PDF;
use crate::specifications::objects::{BoundingBoxable, HitData, Hittable};
use crate::specifications::scene::Environment;


/***** CONSTANTS *****/
/// Determines the minimum size for every of [`AABB`]'s dimensions.
pub const AABB_MIN_DIM_LEN: fty = 0.0001;





/***** LIBRARY *****/
/// The Axis-Aligned Bounding Box (AABB) can be used to cheaply pre-check if we roughly hit an object.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct AABB {
    /// The interval of the AABB over the X-axis.
    pub x: Interval,
    /// The interval of the AABB over the Y-axis.
    pub y: Interval,
    /// The interval of the AABB over the Z-axis.
    pub z: Interval,
}

// Constructors
impl AABB {
    /// Constructor for the AABB that initializes it as an "empty" box around (0, 0, 0).
    ///
    /// Note that this will still pad the AABB to have some none-zero dimensions; specifically,
    /// none of them will every be smaller than [`AABB_MIN_DIM_LEN`].
    ///
    /// # Returns
    /// A new instance of an AABB.
    #[inline]
    pub const fn zeroes() -> Self { Self::new(Interval::empty(), Interval::empty(), Interval::empty()) }

    /// Constructor for the AABB.
    ///
    /// Note that this will always pad the AABB to have some none-zero dimensions; specifically,
    /// none of them will every be smaller than [`AABB_MIN_DIM_LEN`].
    ///
    /// # Arguments
    /// - `x`: The [`Interval`] over the X-axis.
    /// - `y`: The [`Interval`] over the Y-axis.
    /// - `z`: The [`Interval`] over the Z-axis.
    ///
    /// # Returns
    /// A new instance of an AABB.
    #[inline]
    pub const fn new(x: Interval, y: Interval, z: Interval) -> Self {
        Self { x: x.pad(AABB_MIN_DIM_LEN), y: y.pad(AABB_MIN_DIM_LEN), z: z.pad(AABB_MIN_DIM_LEN) }
    }

    /// Constructor for the AABB that computes it from two points.
    ///
    /// Note that this will always pad the AABB to have some none-zero dimensions; specifically,
    /// none of them will every be smaller than [`AABB_MIN_DIM_LEN`].
    ///
    /// # Arguments
    /// - `pos1`: One of the two AABB points.
    /// - `pos2`: The other of the two AABB points.
    ///
    /// # Returns
    /// A new instance of an AABB.
    #[inline]
    pub const fn from_points(pos1: Vec3, pos2: Vec3) -> Self {
        Self::new(Interval::new(pos1.x, pos2.x), Interval::new(pos1.y, pos2.y), Interval::new(pos1.z, pos2.z))
    }
}

// AABB
impl AABB {
    /// Computes a bounding box surrounding ourselves and a given one.
    ///
    /// # Arguments
    /// - `other`: The other box to surround.
    ///
    /// # Returns
    /// A new [`AABB`] that perfectly fits `self` and `other`.
    #[inline]
    pub const fn surround(self, other: Self) -> Self { Self::new(self.x.surround(other.x), self.y.surround(other.y), self.z.surround(other.z)) }



    /// Computes a hit with a given ray quickly to use the AABB as a cheap hit to see if a ray hits
    /// an object's approximate area before computing the expensive hit.
    ///
    /// # Arguments
    /// - `ray`: The [`Ray`] to compute a hit with.
    /// - `t_min`: A minimal `t` (i.e., distance along the Ray from its origin) that we accept.
    /// - `t_max`: A maximal `t` (i.e., distance along the Ray from its origin) that we accept.
    ///
    /// # Returns
    /// Whether the given ray hits this AABB. If so, then the interval of the ray that intersects
    /// with the AABB is given.
    #[inline]
    pub fn hittest(&self, ray: Ray, t_min: fty, t_max: fty) -> Option<Interval> {
        // Compute the hitpoints with the box' intervals
        // The `Interval` takes care to order  them from small to large anyway
        let (invdirx, invdiry, invdirz): (fty, fty, fty) = (1.0 / ray.direct.x, 1.0 / ray.direct.y, 1.0 / ray.direct.z);
        let tx: Interval = Interval::new((self.x.min() - ray.origin.x) * invdirx, (self.x.max() - ray.origin.x) * invdirx);
        let ty: Interval = Interval::new((self.y.min() - ray.origin.y) * invdiry, (self.y.max() - ray.origin.y) * invdiry);
        let tz: Interval = Interval::new((self.z.min() - ray.origin.z) * invdirz, (self.z.max() - ray.origin.z) * invdirz);

        // If it overlaps, it's a hit; otherwise it isn't.
        let hitmin = fty::max(t_min, fty::max(fty::max(tx.min(), ty.min()), tz.min()));
        let hitmax = fty::min(t_max, fty::min(fty::min(tx.max(), ty.max()), tz.max()));
        if hitmin < hitmax {
            // SAFETY: hitmin is guaranteed to be <= hitmax
            Some(unsafe { Interval::new_ordered(hitmin, hitmax) })
        } else {
            None
        }
    }



    /// Gets the interval along a dimensions.
    ///
    /// # Arguments
    /// - `dim`: A number 0-2 that indicates which of the three dimensions.
    ///
    /// # Returns
    /// An [`Interval`] reference of the given `dim`ension.
    #[inline]
    #[track_caller]
    pub const fn dim(&self, dim: usize) -> &Interval { [&self.x, &self.y, &self.z][dim] }

    /// Gets the dimensions of the box.
    ///
    /// # Returns
    /// A triplet of values of the box' dimensions along [X, Y, Z].
    #[inline]
    pub const fn dims(&self) -> [fty; 3] { [self.x.len(), self.y.len(), self.z.len()] }
}

// Hitting
impl BoundingBoxable for AABB {
    #[inline]
    fn aabb(&self, _t_us: u64) -> AABB { *self }
}
impl PDF for AABB {
    #[inline]
    fn value(&self, direct: Ray, _env: &Environment) -> fty { todo!() }

    #[inline]
    fn sample(&self, _t_us: u64, origin: Vec3) -> Vec3 { todo!() }
}
impl Hittable for AABB {
    #[inline]
    fn hit(&self, ray: Ray, t_min: fty, t_max: fty, _env: &Environment) -> Option<HitData> {
        // Compute the hitpoints with the box' intervals
        // The `Interval` takes care to order  them from small to large anyway
        let (invdirx, invdiry, invdirz): (fty, fty, fty) = (1.0 / ray.direct.x, 1.0 / ray.direct.y, 1.0 / ray.direct.z);
        let tx: Interval = Interval::new((self.x.min() - ray.origin.x) * invdirx, (self.x.max() - ray.origin.x) * invdirx);
        let ty: Interval = Interval::new((self.y.min() - ray.origin.y) * invdiry, (self.y.max() - ray.origin.y) * invdiry);
        let tz: Interval = Interval::new((self.z.min() - ray.origin.z) * invdirz, (self.z.max() - ray.origin.z) * invdirz);

        // Compute the overlapping range of the interval. Importantly, remember which sides map to which normal vectors.
        // Ugly, could also have been a bunch of `fty::max()`'s and such
        let (hit0, norm0): (fty, Vec3) = if tx.min() >= ty.min() && tx.min() >= tz.min() {
            (tx.min(), Vec3::new(invdirx / invdirx.abs(), 0.0, 0.0))
        } else if ty.min() >= tx.min() && ty.min() >= tz.min() {
            (ty.min(), Vec3::new(0.0, invdiry / invdiry.abs(), 0.0))
        } else {
            (tz.min(), Vec3::new(0.0, 0.0, invdirz / invdirz.abs()))
        };
        let (hit1, norm1): (fty, Vec3) = if tx.max() <= ty.max() && tx.max() <= tz.max() {
            (tx.max(), Vec3::new(invdirx / invdirx.abs(), 0.0, 0.0))
        } else if ty.max() <= tx.max() && ty.max() <= tz.max() {
            (ty.max(), Vec3::new(0.0, invdiry / invdiry.abs(), 0.0))
        } else {
            (tz.max(), Vec3::new(0.0, 0.0, invdirz / invdirz.abs()))
        };

        // If they all overlap, then we hit (so we miss if the ranges don't overlap)
        // NOTE: Technically a redundant check, actually, because we always happen to be precisely
        // our own AABB and that already gets hitchecked.
        if hit1 <= hit0 {
            return None;
        }

        // Then comes the question: where did we really hit?
        let (hit, norm): (fty, Vec3) = if hit0 >= t_min && hit0 <= t_max {
            (hit0, norm0)
        } else if hit1 >= t_min && hit1 <= t_max {
            (hit1, norm1)
        } else {
            // Last-minute cancallation due to `t_min` and `t_max`
            return None;
        };

        // Create the hitrecord and return
        Some(HitData::new(
            ray,
            ray.at(hit),
            hit,
            norm,
            (0.0, 0.0), // TODO
        ))
    }
}

// Serde
impl<'de> Deserialize<'de> for AABB {
    #[inline(always)]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        struct Visitor;
        impl<'de> de::Visitor<'de> for Visitor {
            type Value = AABB;

            #[inline(always)]
            fn expecting(&self, f: &mut Formatter) -> FResult { write!(f, "an axis-aligned bounding box") }

            #[inline]
            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: de::MapAccess<'de>,
            {
                // Try the three axes
                let mut x = None;
                let mut y = None;
                let mut z = None;
                while let Some((name, int)) = map.next_entry::<String, Interval>()? {
                    if name == "x" {
                        if x.is_some() {
                            return Err(de::Error::custom("Encountered duplicate \"x\"-field"));
                        }
                        x = Some(int);
                    } else if name == "y" {
                        if y.is_some() {
                            return Err(de::Error::custom("Encountered duplicate \"y\"-field"));
                        }
                        y = Some(int);
                    } else if name == "z" {
                        if z.is_some() {
                            return Err(de::Error::custom("Encountered duplicate \"z\"-field"));
                        }
                        z = Some(int);
                    } else {
                        return Err(de::Error::custom(format!("Encountered unknown field {name:?}")));
                    }
                }
                let x = x.ok_or_else(|| de::Error::custom("Field \"x\" not found"))?;
                let y = y.ok_or_else(|| de::Error::custom("Field \"y\" not found"))?;
                let z = z.ok_or_else(|| de::Error::custom("Field \"z\" not found"))?;

                // Build them using new, which is the whole crux of this manual impl! We want to
                // to make sure the intervals are minimally padded.
                Ok(AABB::new(x, y, z))
            }
        }

        deserializer.deserialize_map(Visitor)
    }
}

// Iterators
impl FromIterator<Self> for AABB {
    #[inline]
    fn from_iter<T: IntoIterator<Item = Self>>(iter: T) -> Self {
        let mut res: Option<Self> = None;
        for b in iter {
            if let Some(res) = &mut res {
                *res = Self::surround(*res, b);
            } else {
                res = Some(b);
            }
        }
        res.unwrap_or(AABB::zeroes())
    }
}





#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aabb_from_points() {
        assert_eq!(
            AABB::from_points([0.0, 0.0, 0.0].into(), [1.0, 1.0, 1.0].into()),
            AABB::new(Interval::unit(), Interval::unit(), Interval::unit())
        );
        assert_eq!(
            AABB::from_points([1.0, 1.0, 1.0].into(), [0.0, 0.0, 0.0].into()),
            AABB::new(Interval::unit(), Interval::unit(), Interval::unit())
        );
        assert_eq!(
            AABB::from_points([42.0, 18.0, 0.3].into(), [0.55, -60.0, 3.0].into()),
            AABB::new(Interval::new(0.55, 42.0), Interval::new(-60.0, 18.0), Interval::new(0.3, 3.0))
        );
    }
}
