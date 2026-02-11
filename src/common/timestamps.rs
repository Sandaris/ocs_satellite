use std::time::{Duration, Instant};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Provides monotonic time in microseconds from simulation start
pub struct TimeKeeper {
    simulation_start: Instant,
    elapsed_us: Arc<AtomicU64>,
}

impl TimeKeeper {
    pub fn new() -> Self {
        Self {
            simulation_start: Instant::now(),
            elapsed_us: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Get elapsed time in microseconds since simulation start
    pub fn elapsed_us(&self) -> u64 {
        let actual = self.simulation_start.elapsed().as_micros() as u64;
        self.elapsed_us.store(actual, Ordering::Relaxed);
        actual
    }

    /// Get elapsed time in milliseconds since simulation start
    pub fn elapsed_ms(&self) -> u64 {
        self.elapsed_us() / 1000
    }

    /// Convert duration to microseconds
    pub fn duration_to_us(d: Duration) -> u64 {
        d.as_micros() as u64
    }

    /// Clone for sharing across threads
    pub fn clone_counter(&self) -> Arc<AtomicU64> {
        Arc::clone(&self.elapsed_us)
    }
}

impl Default for TimeKeeper {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for TimeKeeper {
    fn clone(&self) -> Self {
        Self {
            simulation_start: self.simulation_start,
            elapsed_us: Arc::clone(&self.elapsed_us),
        }
    }
}

/// Task execution timing
#[derive(Debug, Clone)]
pub struct ExecutionTiming {
    pub expected_start_us: u64,
    pub actual_start_us: u64,
    pub sensor_read_finish_us: u64,
    pub buffer_insert_finish_us: u64,
    pub actual_finish_us: u64,
}

impl ExecutionTiming {
    pub fn drift_us(&self) -> u64 {
        if self.actual_start_us >= self.expected_start_us {
            self.actual_start_us - self.expected_start_us
        } else {
            self.expected_start_us - self.actual_start_us
        }
    }

    pub fn read_latency_us(&self) -> u64 {
        self.sensor_read_finish_us.saturating_sub(self.actual_start_us)
    }

    pub fn insert_latency_us(&self) -> u64 {
        self.buffer_insert_finish_us.saturating_sub(self.sensor_read_finish_us)
    }

    pub fn total_exec_us(&self) -> u64 {
        self.actual_finish_us.saturating_sub(self.actual_start_us)
    }

    pub fn missed_deadline(&self, deadline_ms: u64) -> bool {
        self.total_exec_us() > deadline_ms * 1000
    }
}
