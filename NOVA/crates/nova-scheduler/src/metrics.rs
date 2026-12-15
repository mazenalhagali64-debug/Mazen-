//! Reproducible inference metrics. Durations are measured by the caller.

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RunMetrics {
    pub time_to_first_token: Duration,
    pub generation_time: Duration,
    pub generated_tokens: u64,
    pub peak_memory_bytes: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MetricsError {
    NoGeneratedTokens,
    ZeroGenerationTime,
}

impl RunMetrics {
    /// Generated tokens per second, excluding time-to-first-token.
    pub fn tokens_per_second(&self) -> Result<f64, MetricsError> {
        if self.generated_tokens == 0 {
            return Err(MetricsError::NoGeneratedTokens);
        }
        let seconds = self.generation_time.as_secs_f64();
        if seconds <= 0.0 {
            return Err(MetricsError::ZeroGenerationTime);
        }
        Ok(self.generated_tokens as f64 / seconds)
    }

    /// End-to-end latency from request start through generation completion.
    pub fn total_latency(&self) -> Duration {
        self.time_to_first_token + self.generation_time
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_generation_rate() {
        let m = RunMetrics {
            time_to_first_token: Duration::from_millis(200),
            generation_time: Duration::from_secs(2),
            generated_tokens: 40,
            peak_memory_bytes: Some(1024),
        };
        assert_eq!(m.tokens_per_second().unwrap(), 20.0);
        assert_eq!(m.total_latency(), Duration::from_millis(2200));
    }

    #[test]
    fn rejects_empty_generation() {
        let m = RunMetrics {
            time_to_first_token: Duration::ZERO,
            generation_time: Duration::from_secs(1),
            generated_tokens: 0,
            peak_memory_bytes: None,
        };
        assert_eq!(m.tokens_per_second(), Err(MetricsError::NoGeneratedTokens));
    }
}
