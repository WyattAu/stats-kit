# stats-kit

Law-checked statistics core: online Welford estimators (mean, sample
variance, covariance — each with its standard error) and sorted
type-7 quantiles, one home for the estate's estimator layer.

Created from the 2026-12-27 fundamentals census: percentiles are
implemented independently in four repos (`analytics-kit`,
`crawlkit-budget-check`, `crawlkit-scanner`, `bench-kit`), and
`analytics-kit` re-derives means/covariance internally for
regression, frontier, and attribution. This kit is the one
implementation those sites adopt (adoption tracked in
estate-registries ideas).

## Claims (stated honestly)

- Every estimator is **law-checked** in `tests/laws.rs` on
  exactly-representable fixtures: translation invariance, permutation
  symmetry, Welford ≡ two-pass, the standard-error identity
  (`sqrt(variance / n)`), covariance-of-x-with-x = variance, and
  quantile monotonicity. Six laws, zero float-tolerance excuses.
- Every estimator carries its **standard error** — the uncertainty
  entry point (EP-1 observation machinery). Full error-propagation
  types are deferred to a named consumer (skygauge measurement
  pipeline), not built speculatively (EP-3).
- Dual-mode: std intrinsics or libm under `no_std` (analytics-kit delegate pattern); no unsafe; zero deps beyond libm.
- Quantile definition: **type-7** (numpy default), total (`Option`),
  caller pre-sorts. Boundary: nearest-rank latency-budget percentiles
  are `percentile-kit`'s concern (runtime tracker, conservative
  definition) — different definition, different purpose; do not unify.
- Refused by design: probability distributions, hypothesis testing,
  simulation, domain statistics (one concern).

## Usage

```rust
use stats::online::Mean;
use stats::quantile::quantile;

let mut w = Mean::new();
for x in [1.0, 2.0, 3.0, 4.0] {
    w.push(x);
}
// mean 2.5, std_err = sqrt(5/3 / 4)
let mut sorted = [4.0f64, 1.0, 3.0, 2.0];
sorted.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
assert_eq!(quantile(&sorted, 0.5), Some(2.5));
```
