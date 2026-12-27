# Changelog

All notable changes to stats-kit. Format: Keep a Changelog; versioning: semver.

## [0.1.0] - 2026-12-27

### Added

- `online::Mean` — Welford accumulator: mean, sample variance
  (Bessel), standard error.
- `online::Covariance` — Welford-paired accumulator: sample
  covariance.
- `quantile::quantile` / `quantile::percentile` — type-7 linear
  interpolation over a caller-sorted slice, total via `Option`.
- Six laws in `tests/laws.rs`: translation invariance, permutation
  symmetry, Welford ≡ two-pass, std-err identity, covariance = Var(x,x),
  quantile monotonicity — all on exactly-representable fixtures.
- Survey note (2026-12-27, fundamentals census): percentile/quantile
  duplication in four repos (analytics-kit, crawlkit-budget-check,
  crawlkit-scanner, bench-kit); means/covariance re-derived inside
  analytics-kit per domain. Adoption sweep tracked in
  estate-registries ideas.
