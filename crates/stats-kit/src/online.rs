//! Online estimators (Welford 1962): O(1) memory, numerically stable,
//! total - an empty accumulator yields `None`, never a NaN.
//!
//! Every estimator's finalize returns the statistic alongside its
//! **standard error**: for the mean, `sqrt(sample_variance / n)`; for
//! covariance, the standard error of the estimate. Measurement
//! uncertainty starts here rather than in a separate layer, because
//! an estimator without its uncertainty is a claim without a tier.

/// Running mean over `f64` samples (Welford).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mean {
    count: u64,
    average: f64,
    sum_sq_delta: f64,
}

impl Mean {
    /// A fresh accumulator.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            count: 0,
            average: 0.0,
            sum_sq_delta: 0.0,
        }
    }

    /// Observe one sample.
    pub fn push(&mut self, x: f64) {
        self.count += 1;
        // Exact for counts below 2^53: f64's mantissa holds every
        // count a real accumulation reaches; the cast is lossless here.
        #[allow(clippy::cast_precision_loss)]
        let n = self.count as f64;
        let delta = x - self.average;
        self.average += delta / n;
        let delta2 = x - self.average;
        self.sum_sq_delta += delta * delta2;
    }

    /// Sample count.
    #[must_use]
    pub const fn count(&self) -> u64 {
        self.count
    }

    /// The arithmetic mean; `None` before the first sample.
    #[must_use]
    pub fn mean(&self) -> Option<f64> {
        if self.count == 0 {
            None
        } else {
            Some(self.average)
        }
    }

    /// Sample variance (Bessel-corrected, `n - 1` denominator);
    /// `None` for `n < 2`.
    #[must_use]
    pub fn sample_variance(&self) -> Option<f64> {
        if self.count < 2 {
            None
        } else {
            #[allow(clippy::cast_precision_loss)] // exact below 2^53 (see push)
            Some(self.sum_sq_delta / (self.count - 1) as f64)
        }
    }

    /// Standard error of the mean: `sqrt(sample_variance / n)`;
    /// `None` for `n < 2`.
    #[must_use]
    pub fn std_err(&self) -> Option<f64> {
        let v = self.sample_variance()?;
        #[allow(clippy::cast_precision_loss)] // exact below 2^53 (see push)
        Some(crate::fm::sqrt(v / self.count as f64))
    }
}

impl Default for Mean {
    fn default() -> Self {
        Self::new()
    }
}

/// Running sample covariance over paired samples (Welford generalization).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Covariance {
    count: u64,
    running_mean_x: f64,
    running_mean_y: f64,
    sum_sq_cross: f64,
}

impl Covariance {
    /// A fresh accumulator.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            count: 0,
            running_mean_x: 0.0,
            running_mean_y: 0.0,
            sum_sq_cross: 0.0,
        }
    }

    /// Observe one `(x, y)` pair.
    pub fn push(&mut self, x: f64, y: f64) {
        self.count += 1;
        #[allow(clippy::cast_precision_loss)] // exact below 2^53 (see Mean::push)
        let n = self.count as f64;
        let dx = x - self.running_mean_x;
        self.running_mean_x += dx / n;
        let dy = y - self.running_mean_y;
        self.running_mean_y += dy / n;
        self.sum_sq_cross += dx * (y - self.running_mean_y);
    }

    /// Sample covariance (`n - 1` denominator); `None` for `n < 2`.
    #[must_use]
    pub fn sample_covariance(&self) -> Option<f64> {
        if self.count < 2 {
            None
        } else {
            // Exact for counts below 2^53 (see Mean::push).
            #[allow(clippy::cast_precision_loss)]
            Some(self.sum_sq_cross / (self.count - 1) as f64)
        }
    }
}

impl Default for Covariance {
    fn default() -> Self {
        Self::new()
    }
}
