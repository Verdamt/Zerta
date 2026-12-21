use crate::error::CoreError;
use std::collections::VecDeque;

/// A timestamped telemetry sample stored inside a [`RingSeries`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingSample<T> {
    /// Monotonic or epoch timestamp in milliseconds.
    pub timestamp_ms: u64,
    /// Sample payload value.
    pub value: T,
}

/// Fixed-capacity time-series ring buffer used for CPU and Network streaming charts.
#[derive(Debug, Clone)]
pub struct RingSeries<T> {
    capacity: usize,
    samples: VecDeque<RingSample<T>>,
}

impl<T> RingSeries<T> {
    /// Creates a new bounded ring series with the given non-zero capacity.
    pub fn new(capacity: usize) -> Result<Self, CoreError> {
        if capacity == 0 {
            return Err(CoreError::InvalidParameter(
                "RingSeries capacity must be greater than zero",
            ));
        }
        Ok(Self {
            capacity,
            samples: VecDeque::with_capacity(capacity),
        })
    }

    /// Maximum number of samples retained.
    #[must_use]
    pub const fn capacity(&self) -> usize {
        self.capacity
    }

    /// Current number of samples stored.
    #[must_use]
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    /// Returns `true` when no samples have been recorded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// Pushes a new sample, evicting the oldest if at capacity.
    pub fn push(&mut self, timestamp_ms: u64, value: T) {
        if self.samples.len() == self.capacity {
            let _ = self.samples.pop_front();
        }
        self.samples.push_back(RingSample {
            timestamp_ms,
            value,
        });
    }

    /// Iterates samples from oldest to newest.
    pub fn iter(&self) -> impl Iterator<Item = &RingSample<T>> {
        self.samples.iter()
    }

    /// Returns the most recently pushed sample, if any.
    #[must_use]
    pub fn latest(&self) -> Option<&RingSample<T>> {
        self.samples.back()
    }

    /// Clears all samples while retaining allocated capacity.
    pub fn clear(&mut self) {
        self.samples.clear();
    }
}

impl RingSeries<f32> {
    /// Returns `(min, max)` across finite samples, or `None` if no finite samples exist.
    #[must_use]
    pub fn min_max(&self) -> Option<(f32, f32)> {
        let mut min = f32::INFINITY;
        let mut max = f32::NEG_INFINITY;
        let mut found = false;
        for sample in &self.samples {
            if sample.value.is_finite() {
                min = min.min(sample.value);
                max = max.max(sample.value);
                found = true;
            }
        }
        found.then_some((min, max))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_capacity() {
        assert!(RingSeries::<f32>::new(0).is_err());
    }

    #[test]
    fn evicts_oldest_and_tracks_min_max() {
        let mut series = RingSeries::new(3).unwrap();
        series.push(100, 10.0_f32);
        series.push(200, 50.0);
        series.push(300, 20.0);
        series.push(400, 35.0);

        assert_eq!(series.len(), 3);
        let vals: Vec<f32> = series.iter().map(|s| s.value).collect();
        assert_eq!(vals, vec![50.0, 20.0, 35.0]);
        assert_eq!(series.min_max(), Some((20.0, 50.0)));
        assert_eq!(series.latest().map(|s| s.timestamp_ms), Some(400));
    }
}
