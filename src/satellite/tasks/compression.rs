use crate::common::*;

/// Data compression task
pub struct CompressionTask {
    pub config: TaskConfig,
}

impl CompressionTask {
    pub fn new() -> Self {
        Self {
            config: TaskConfig::compression(),
        }
    }

    pub fn compress(&self, samples: &[TelemetrySample]) -> usize {
        // Simulate compression: reduce size by 40-60%
        let original_size = samples.len() * 24; // 24 bytes per sample
        (original_size as f32 * (0.4 + rand::random::<f32>() * 0.2)) as usize
    }
}
