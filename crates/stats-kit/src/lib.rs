//! Law-checked statistics core: online Welford estimators and sorted
//! quantiles, one home, so the estate stops re-deriving means and
//! percentiles per domain.
//!
//! Created from the 2026-12-27 fundamentals census: percentiles/
//! quantiles are implemented independently in four estate repos
//! (`analytics-kit` study/tail/widget, `crawlkit-budget-check`,
//! `crawlkit-scanner` metrics, `bench-kit`), and `analytics-kit`
//! re-derives means/covariance internally for regression, frontier,
//! and attribution - the same estimators, hand-rolled per site.
//! This kit is the one implementation those sites adopt.
//!
//! # Laws (stated honestly)
//!
//! Every estimator is law-checked in `tests/laws.rs` on
//! exactly-representable fixtures (integers and halves, no float
//! tolerance excuses): translation invariance of the mean, permutation
//! symmetry, Welford ≡ two-pass, monotone quantiles, and
//! `std_err = sqrt(variance / n)`. The uncertainty story: estimators
//! carry their **standard error** - the estate's category-3
//! observation machinery (EP-1) starts here, with skygauge's
//! measurement pipeline as the named future consumer.
//!
//! # Scope
//!
//! One concern: estimators. No distributions (Normal/Binomial — zero
//! estate duplication, EP-3 refusal), no hypothesis testing, no
//! simulation. Domain statistics (risk metrics, factor models) stay
//! in `analytics-kit`, which adopts this core.
//!
//! Dual-mode (mirroring analytics-kit): `std` feature uses native
//! floor/sqrt; without it, `libm` provides them under `no_std`. The
//! quantile definition is interpolation (type-7) — **nearest-rank
//! latency-budget percentiles are `percentile-kit`'s concern**, a
//! different definition for a different purpose; do not unify them.

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

/// Float intrinsics: std delegates to native methods, `no_std` to libm
/// (the analytics-kit delegate pattern).
pub(crate) mod fm {
    #[cfg(feature = "std")]
    pub fn floor(x: f64) -> f64 {
        x.floor()
    }
    #[cfg(feature = "std")]
    pub fn sqrt(x: f64) -> f64 {
        x.sqrt()
    }
    #[cfg(feature = "std")]
    pub fn ceil(x: f64) -> f64 {
        x.ceil()
    }
    #[cfg(not(feature = "std"))]
    pub fn floor(x: f64) -> f64 {
        libm::floor(x)
    }
    #[cfg(not(feature = "std"))]
    pub fn sqrt(x: f64) -> f64 {
        libm::sqrt(x)
    }
    #[cfg(not(feature = "std"))]
    pub fn ceil(x: f64) -> f64 {
        libm::ceil(x)
    }
}

pub mod online;
pub mod quantile;
