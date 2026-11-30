//  INTERVAL.rs
//    by Lut99
//
//  Description:
//!   Contributes [`Interval`].
//

#[cfg(feature = "serde")]
use std::fmt::{Formatter, Result as FResult};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize, de, ser};

use super::fty;


/***** LIBRARY *****/
/// Defines an interval that is ALWAYS ordered from small to large.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval(fty, fty);

// Constructors
impl Interval {
    /// Constructor for an Interval that creates it as an empty interval starting at `0`.
    ///
    /// # Returns
    /// A new Interval with ordered values but empty.
    #[inline]
    pub const fn empty() -> Self { Self(0.0, 0.0) }

    /// Constructor for an Interval that creates it as an interval of length 1 starting at `0`.
    ///
    /// # Returns
    /// A new Interval with ordered values.
    #[inline]
    pub const fn unit() -> Self { Self(0.0, 1.0) }

    /// Constructor for an Interval that creates an infinite interval in both directions.
    ///
    /// # Returns
    /// A new Interval that encompasses Everything.
    #[inline]
    pub const fn infinite() -> Self { Self(-fty::INFINITY, fty::INFINITY) }

    /// Constructor for an Interval that creates it from any two values.
    ///
    /// The values are automatically internally ordered.
    ///
    /// If you're absolutely sure they're already ordered, see [`Interval::new_ordered()`].
    ///
    /// # Arguments
    /// - `v1`: The first value.
    /// - `v2`: The second value.
    ///
    /// # Returns
    /// A new Interval with ordered values.
    #[inline]
    pub const fn new(v1: fty, v2: fty) -> Self { if v1 <= v2 { Self(v1, v2) } else { Self(v2, v1) } }

    /// Constructor for an Interval that creates it from two ordered values.
    ///
    /// # Arguments
    /// - `v1`: The smaller/equal value.
    /// - `v2`: The equal/larger value.
    ///
    /// # Safety
    /// You must make sure that `v1` is smaller than or equal to `v2` to uphold this struct's
    /// assumption.
    ///
    /// # Returns
    /// A new Interval with ordered values.
    #[inline]
    pub const unsafe fn new_ordered(v1: fty, v2: fty) -> Self { Self(v1, v2) }
}

// Opts
impl Interval {
    /// Checks if this interval overlaps with another one.
    ///
    /// # Arguments
    /// - `other`: The other interval to check overlap with.
    ///
    /// # Returns
    /// True if they overlap, or false otherwise.
    #[inline]
    pub const fn overlaps_with(self, other: Self) -> bool {
        // https://stackoverflow.com/a/3269471
        self.0 <= other.1 && other.0 <= self.1
    }



    /// Translates the whole interval by a fixed amount.
    ///
    /// # Arguments
    /// - `offset`: The value to translate with.
    ///
    /// # Returns
    /// A new Interval that has `min` and `max` increased by `offset`.
    #[inline]
    pub const fn translate(self, value: fty) -> Self { Self(self.0 + value, self.1 + value) }

    /// Computes a new interval surrounding ourselves and a given one.
    ///
    /// # Arguments
    /// - `other`: The other interval to surround.
    ///
    /// # Returns
    /// A new Interval that perfectly fits `self` and `other`.
    #[inline]
    pub const fn surround(self, other: Self) -> Self { Self(fty::min(self.0, other.0), fty::max(self.1, other.1)) }

    /// Pads this interval to be at least some length.
    ///
    /// This is done by extending the end of the interval a little bit.
    ///
    /// # Arguments
    /// - `min_len`: The minimum length to pad to.
    ///
    /// # Returns
    /// Self but with at least [`AABB_MIN_DIM_LEN`] length.
    #[inline]
    pub const fn pad(self, min_len: fty) -> Self { if self.len() < min_len { Self(self.0, self.0 + min_len) } else { self } }
}

// Accessors
impl Interval {
    /// Returns the minimum value in the interval.
    #[inline]
    pub const fn min(self) -> fty { self.0 }

    /// Returns the maximum value in the interval.
    #[inline]
    pub const fn max(self) -> fty { self.1 }

    /// Returns the length of the interval, i.e., [`Interval::max()`] - [`Interval::min()`].
    #[inline]
    pub const fn len(self) -> fty { self.1 - self.0 }
}

// Serde
#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for Interval {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct IntervalVisitor;
        impl<'de> de::Visitor<'de> for IntervalVisitor {
            type Value = Interval;

            #[inline]
            fn expecting(&self, f: &mut Formatter) -> FResult { write!(f, "an interval of a minimum value and a maximum value") }

            #[inline]
            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: de::SeqAccess<'de>,
            {
                // Get the next two elements - and only two
                let v1: fty = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
                let v2: fty = seq.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;
                if seq.next_element::<fty>()?.is_some() {
                    return Err(de::Error::invalid_length(3, &self));
                }

                // Use that to build self
                Ok(Interval::new(v1, v2))
            }
        }

        deserializer.deserialize_seq(IntervalVisitor)
    }
}
#[cfg(feature = "serde")]
impl Serialize for Interval {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use ser::SerializeSeq as _;

        let mut seq = serializer.serialize_seq(Some(2))?;
        seq.serialize_element(&self.0)?;
        seq.serialize_element(&self.1)?;
        seq.end()
    }
}
