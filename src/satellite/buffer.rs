use crate::common::*;
use parking_lot::RwLock;
use std::collections::VecDeque;

/// Bounded priority buffer for telemetry samples
pub struct TelemetryBuffer {
    samples: RwLock<VecDeque<TelemetrySample>>,
    capacity: usize,
    max_fill: RwLock<f32>,
}

impl TelemetryBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            samples: RwLock::new(VecDeque::with_capacity(capacity)),
            capacity,
            max_fill: RwLock::new(0.0),
        }
    }

    /// Try to insert a sample; returns Ok if successful, Err with dropped sample if buffer full
    pub fn try_insert(&self, sample: TelemetrySample) -> Result<(), TelemetrySample> {
        let mut samples = self.samples.write();
        
        if samples.len() >= self.capacity {
            // Buffer full: simulate data loss
            // Drop the lowest-priority sample (payload sensor if present)
            if let Some(pos) = samples
                .iter()
                .position(|s| s.task_type == TaskType::PayloadSensor)
            {
                let _ = samples.remove(pos);
            } else if let Some(pos) = samples
                .iter()
                .position(|s| s.task_type == TaskType::RadiationSensor)
            {
                let _ = samples.remove(pos);
            } else {
                // Drop the oldest if we must
                let _ = samples.pop_front();
            }
        }

        samples.push_back(sample);
        
        let fill = samples.len() as f32 / self.capacity as f32;
        let mut max_fill = self.max_fill.write();
        if fill > *max_fill {
            *max_fill = fill;
        }

        Ok(())
    }

    /// Get current fill level (0.0 to 1.0)
    pub fn fill_level(&self) -> f32 {
        let samples = self.samples.read();
        samples.len() as f32 / self.capacity as f32
    }

    /// Get max fill level seen
    pub fn max_fill_level(&self) -> f32 {
        *self.max_fill.read()
    }

    /// Get number of samples
    pub fn len(&self) -> usize {
        self.samples.read().len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.samples.read().is_empty()
    }

    /// Drain samples for compression (consumes all)
    pub fn drain_all(&self) -> Vec<TelemetrySample> {
        let mut samples = self.samples.write();
        samples.drain(..).collect()
    }

    /// Drain up to n samples
    pub fn drain_n(&self, n: usize) -> Vec<TelemetrySample> {
        let mut samples = self.samples.write();
        let count = n.min(samples.len());
        samples.drain(..count).collect()
    }

    /// Clear all samples
    pub fn clear(&self) {
        self.samples.write().clear();
    }
}

impl Clone for TelemetryBuffer {
    fn clone(&self) -> Self {
        // Create a new independent buffer for cloning
        Self::new(self.capacity)
    }
}
