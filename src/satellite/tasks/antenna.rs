use crate::common::*;

/// Antenna alignment task
pub struct AntennaAlignmentTask {
    pub config: TaskConfig,
}

impl AntennaAlignmentTask {
    pub fn new() -> Self {
        Self {
            config: TaskConfig::antenna_alignment(),
        }
    }

    pub fn execute(&self) -> (f32, f32) {
        // Simulate antenna pointing angles
        let yaw = rand::random::<f32>() * 360.0;
        let pitch = (rand::random::<f32>() * 180.0) - 90.0;
        (yaw, pitch)
    }
}
