//! Turnkey Client to interact with the Turnkey API
//! See <https://docs.turnkey.com>
use rand::Rng;
use std::{ops::RangeInclusive, time::Duration};

#[derive(Debug, Clone)]
pub struct RetryConfig {
    /// First backoff, before capping and jitter.
    pub initial_delay: Duration,
    /// Scales the backoff after each attempt.
    pub multiplier: f64,
    /// Maximum delay between retries to cap the time between retries.
    pub max_delay: Duration,
    /// Maximum number of retries. Zero or negative values disable retries.
    pub max_retries: i32,
}

impl Default for RetryConfig {
    fn default() -> Self {
        RetryConfig {
            initial_delay: Duration::from_millis(500),
            multiplier: 2.0,
            max_delay: Duration::from_secs(5),
            max_retries: 6,
        }
    }
}

impl RetryConfig {
    /// Returns a `RetryConfig` which doesn't allow any retries
    /// Use this if you do not want the `TurnkeyClient` to retry on your behalf.
    /// If you need a retry configuration, look at `::default()`
    pub fn none() -> Self {
        RetryConfig {
            initial_delay: Duration::from_millis(0),
            multiplier: 0.0,
            max_delay: Duration::from_secs(0),
            max_retries: 0,
        }
    }

    /// Returns the delay to wait after `attempt_count` attempts. It starts at 1.
    ///
    /// The backoff is `initial_delay * multiplier^(attempt_count - 1)`, capped at `max_delay`.
    /// The delay is a random value in `[backoff / 2, backoff]` ("equal jitter"), so clients
    /// do not retry in lockstep and the result never exceeds `max_delay`.
    ///
    /// # Panics
    ///
    /// Panics if the attempt count is nonpositive or exceeds `max_retries`, or if the computed
    /// delay cannot be represented as a `Duration`.
    pub fn compute_delay(&self, attempt_count: i32) -> Duration {
        rand::thread_rng().gen_range(self.jitter_range(attempt_count))
    }

    /// Returns the inclusive range from half the capped backoff to the full capped backoff.
    fn jitter_range(&self, attempt_count: i32) -> RangeInclusive<Duration> {
        assert!(attempt_count > 0, "attempt_count must be positive");
        assert!(
            attempt_count <= self.max_retries,
            "attempt_count ({}) is greater than max_retries ({})",
            attempt_count,
            self.max_retries
        );

        let factor = self.multiplier.powi(attempt_count - 1);
        let backoff = self.initial_delay.mul_f64(factor).min(self.max_delay);

        backoff / 2..=backoff
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn jitter_range_grows_with_exponential_backoff() {
        let config = RetryConfig::default();
        assert_eq!(
            config.jitter_range(1),
            Duration::from_millis(250)..=Duration::from_millis(500)
        );
        assert_eq!(
            config.jitter_range(3),
            Duration::from_secs(1)..=Duration::from_secs(2)
        );
    }

    #[test]
    fn jitter_range_preserves_exact_cap() {
        // The cap cannot round-trip through f64 seconds.
        let max_delay = Duration::new(1 << 24, 2);
        let config = RetryConfig {
            initial_delay: Duration::from_secs(1 << 24),
            max_delay,
            ..RetryConfig::default()
        };
        assert_eq!(config.jitter_range(2), max_delay / 2..=max_delay);
    }

    #[test]
    fn compute_delay_samples_within_the_jitter_range() {
        let config = RetryConfig::default();
        let range = Duration::from_secs(1)..=Duration::from_secs(2);
        for _ in 0..16 {
            assert!(range.contains(&config.compute_delay(3)));
        }
    }

    #[test]
    #[should_panic(expected = "attempt_count must be positive")]
    fn compute_delay_rejects_zero_attempts() {
        RetryConfig::default().compute_delay(0);
    }

    #[test]
    #[should_panic(expected = "attempt_count must be positive")]
    fn compute_delay_rejects_negative_attempts() {
        RetryConfig::default().compute_delay(-1);
    }

    #[test]
    #[should_panic(expected = "attempt_count (7) is greater than max_retries (6)")]
    fn compute_delay_rejects_attempts_past_the_default_limit() {
        RetryConfig::default().compute_delay(7);
    }
}
