//! The laws: every claim in lib.rs, checked on exactly-representable
//! fixtures (integers and halves - no float tolerance excuses).
//! Translation invariance, permutation symmetry, Welford ≡ two-pass,
//! monotone quantiles, and the standard-error identity.

use stats::online::{Covariance, Mean};
use stats::quantile::quantile;

fn data() -> [f64; 8] {
    [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]
}

/// Law 1 (translation invariance): mean(x + c) = mean(x) + c, exactly,
/// for c = 1024.0 (a power of two - no rounding at any step).
#[test]
fn mean_is_translation_invariant() {
    let mut a = Mean::new();
    let mut b = Mean::new();
    for &x in &data() {
        a.push(x);
        b.push(x + 1024.0);
    }
    assert_eq!(b.mean(), Some(a.mean().unwrap_or_default() + 1024.0));
}

/// Law 2 (permutation symmetry): order of observation cannot change
/// the mean or the sample variance (sums of the same multiset).
#[test]
fn estimators_are_permutation_symmetric() {
    let forward = data();
    let mut backward = data();
    backward.reverse();
    let mut fa = Mean::new();
    let mut ba = Mean::new();
    for &x in &forward {
        fa.push(x);
    }
    for &x in &backward {
        ba.push(x);
    }
    assert_eq!(fa.mean(), ba.mean());
    assert_eq!(fa.sample_variance(), ba.sample_variance());
    assert_eq!(fa.std_err(), ba.std_err());
}

/// Law 3 (Welford ≡ two-pass): on integer fixtures both algorithms are
/// exact, so they must agree bit-for-bit.
#[test]
fn welford_matches_two_pass() {
    let xs = data();
    let mut w = Mean::new();
    for &x in &xs {
        w.push(x);
    }
    // Exact: 8 elements, far below 2^53.
    #[allow(clippy::cast_precision_loss)]
    let n = xs.len() as f64;
    let sum: f64 = xs.iter().sum();
    let mean_two_pass = sum / n;
    let var_two_pass = xs
        .iter()
        .map(|x| (x - mean_two_pass) * (x - mean_two_pass))
        .sum::<f64>()
        / (n - 1.0);
    assert_eq!(w.mean(), Some(mean_two_pass));
    assert_eq!(w.sample_variance(), Some(var_two_pass));
}

/// Law 4 (standard-error identity): `std_err = sqrt(sample_variance / n)`,
/// exactly, on a fixture where every quantity is representable:
/// two samples at 1.0 and 3.0: mean 2.0, sample variance 2.0
/// (deviations ±1, squared sum 2, Bessel `n - 1 = 1`), `std_err`
/// sqrt(2.0 / 2.0) = 1.0.
#[test]
fn std_err_identity() {
    let mut w = Mean::new();
    w.push(1.0);
    w.push(3.0);
    assert_eq!(w.mean(), Some(2.0));
    assert_eq!(w.sample_variance(), Some(2.0));
    assert_eq!(w.std_err(), Some(1.0));
}

/// Law 5 (covariance identity): Cov(x, x) = Var(x), exactly, on
/// integer fixtures.
#[test]
fn covariance_of_x_with_x_is_variance() {
    let xs = data();
    let mut c = Covariance::new();
    let mut w = Mean::new();
    for &x in &xs {
        c.push(x, x);
        w.push(x);
    }
    assert_eq!(c.sample_covariance(), w.sample_variance());
}

/// Law 6 (monotone quantiles): q(0.25) ≤ q(0.5) ≤ q(0.75) on a
/// sorted fixture; quantile of the min is the min, of the max the max.
#[test]
fn quantiles_are_monotone() {
    let mut s = data();
    s.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let (q1, q2, q3) = (
        quantile(&s, 0.25).unwrap_or_default(),
        quantile(&s, 0.5).unwrap_or_default(),
        quantile(&s, 0.75).unwrap_or_default(),
    );
    assert!(q1 <= q2 && q2 <= q3);
    assert_eq!(quantile(&s, 0.0), Some(1.0));
    assert_eq!(quantile(&s, 1.0), Some(8.0));
}
