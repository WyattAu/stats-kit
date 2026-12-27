//! Sorted quantiles: the type-7 definition (linear interpolation
//! between order statistics - the numpy/pandas default), total over
//! empty input via `Option`.
//!
//! Sorting is the caller's job (this module never copies): pass an
//! already-`sort_unstable`ed slice. Monotonicity in `q` is law-tested.

/// The `ratio`-quantile (`0.0 ≤ ratio ≤ 1.0`) of an **ascending-sorted**
/// slice, by linear interpolation between order statistics.
/// `None` on an empty slice or out-of-range `ratio`.
#[must_use]
pub fn quantile(sorted: &[f64], ratio: f64) -> Option<f64> {
    if sorted.is_empty() || !(0.0..=1.0).contains(&ratio) {
        return None;
    }
    let len = sorted.len();
    // Exact: slice lengths below 2^53 are held exactly by f64.
    #[allow(clippy::cast_precision_loss)]
    let position = (len - 1) as f64 * ratio;
    // floor/ceil return integral values by definition, and position ≥ 0
    // (ratio ≥ 0, len ≥ 1), so both casts are exact and sign-safe.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let lower_idx = crate::fm::floor(position) as usize;
    let lower = *sorted.get(lower_idx)?;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let upper_idx = crate::fm::ceil(position) as usize;
    let upper = *sorted.get(upper_idx)?;
    // lower_idx ≤ position (by construction), so the cast back is
    // exact — position itself is exact (see above).
    #[allow(clippy::cast_precision_loss)]
    Some(lower + (position - lower_idx as f64) * (upper - lower))
}

/// The `p`-percentile (`0.0 ≤ p ≤ 100.0`): `quantile(sorted, p / 100)`.
#[must_use]
pub fn percentile(sorted: &[f64], p: f64) -> Option<f64> {
    quantile(sorted, p / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantiles_of_one_two_three() {
        let s = [1.0, 2.0, 3.0];
        assert_eq!(quantile(&s, 0.0), Some(1.0));
        assert_eq!(quantile(&s, 0.5), Some(2.0));
        assert_eq!(quantile(&s, 1.0), Some(3.0));
        // Type-7 at the quarter: h = 0.5 → interpolate(1, 2) = 1.5.
        assert_eq!(quantile(&s, 0.25), Some(1.5));
    }

    #[test]
    fn empty_is_none_and_out_of_range_is_none() {
        assert_eq!(quantile(&[], 0.5), None);
        assert_eq!(quantile(&[1.0], 1.5), None);
        assert_eq!(quantile(&[1.0], -0.1), None);
        assert_eq!(percentile(&[1.0, 2.0], 100.0), Some(2.0));
    }
}
