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
//! One concern: estimators. No distributions (Normal/Binomial - zero
//! estate duplication, EP-3 refusal), no hypothesis testing, no
//! simulation. Domain statistics (risk metrics, factor models) stay
//! in `analytics-kit`, which adopts this core.
//!
//! std (not `no_std`): quantile interpolation needs `floor`, the
//! standard error needs `sqrt` - core floats lack both, and a libm
//! dependency would break the zero-deps leaf contract.

#![forbid(unsafe_code)]

pub mod online;
pub mod quantile;
