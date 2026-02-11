use crate::common::*;

/// Thermal sensor task
pub struct ThermalTask {
    pub config: TaskConfig,
}

impl ThermalTask {
    pub fn new() -> Self {
        Self {
            config: TaskConfig::thermal(),
        }
    }

    pub fn execute(&self) -> f32 {
        // Simulate thermal sensor reading
        45.2 + (rand::random::<f32>() * 5.0)
    }
}
