# AGENTS.md

Law-checked statistics core: online Welford estimators (mean, sample
variance, covariance — each carrying its standard error) and sorted
type-7 quantiles. Created 2026-12-27 from the fundamentals census:
percentile/quantile implementations duplicated across four estate
repos (analytics-kit study/tail/widget, crawlkit-budget-check,
crawlkit-scanner, bench-kit), means/covariance re-derived inside
analytics-kit per domain. Leaf crate (L0): zero deps, `no_std` +
alloc, no unsafe, tier-A lints.

## The contract

- One concern: **estimators**. No distributions (Normal/Binomial/PDF
  — zero estate duplication as of 2026-12-27, EP-3 refusal until
  consumers exist), no hypothesis testing, no simulation, no domain
  statistics (risk metrics stay in analytics-kit, which adopts this
  core).
- Every estimator is **law-checked** in `tests/laws.rs` on
  exactly-representable fixtures (integers and halves): translation
  invariance, permutation symmetry, Welford ≡ two-pass, std-err
  identity, covariance-of-x-with-x = variance, monotone quantiles.
  A new estimator lands with its law or not at all.
- Every estimator carries its **uncertainty** (standard error) — an
  estimate without its uncertainty is a claim without a tier (EP-1
  observation machinery). Named first consumer for full error
  propagation: skygauge's measurement pipeline.
- Total API: empty input yields `None`, never NaN, never a panic
  (`panic`/`unwrap`/`expect`/`indexing_slicing` all denied; quantile
  reads via `get`).
- Quantile definition is fixed: **type-7** (linear interpolation
  between order statistics), sorted input, caller sorts — never
  silently copy. Changing the definition is a BREAKING change.
- Boundary: nearest-rank latency-budget percentiles are
  `percentile-kit`'s concern (runtime tracker, conservative
  definition) — different definition, different purpose; do not
  unify the two crates.
- Do not add dependencies (runtime or dev). This crate is a leaf
  every repo can adopt.
- CI pins rust-kit@`d4917eaa` (kit-v1, tier b).
