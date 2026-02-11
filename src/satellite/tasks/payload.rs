use crate::common::*;

/// Payload sensor task
pub struct PayloadTask {
    pub config: TaskConfig,
}

impl PayloadTask {
    pub fn new() -> Self {
        Self {
            config: TaskConfig::payload(),
        }
    }

    pub fn execute(&self) -> f32 {
        // Simulate payload/camera sensor reading
        1024.5 + (rand::random::<f32>() * 100.0)
    }
}
