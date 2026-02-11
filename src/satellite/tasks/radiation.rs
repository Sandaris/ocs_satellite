use crate::common::*;

/// Radiation sensor task
pub struct RadiationTask {
    pub config: TaskConfig,
}

impl RadiationTask {
    pub fn new() -> Self {
        Self {
            config: TaskConfig::radiation(),
        }
    }

    pub fn execute(&self) -> f32 {
        // Simulate radiation sensor reading
        0.85 + (rand::random::<f32>() * 0.3)
    }
}
