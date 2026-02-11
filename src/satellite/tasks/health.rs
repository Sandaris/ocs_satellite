use crate::common::*;

/// Health monitoring task
pub struct HealthMonitoringTask {
    pub config: TaskConfig,
}

impl HealthMonitoringTask {
    pub fn new() -> Self {
        Self {
            config: TaskConfig::health_monitoring(),
        }
    }

    pub fn execute(&self, buffer_fill: f32) -> HealthStatus {
        HealthStatus {
            battery_ok: true,
            cpu_load_ok: (buffer_fill < 0.8),
            thermal_ok: true,
            disk_ok: true,
        }
    }
}

pub struct HealthStatus {
    pub battery_ok: bool,
    pub cpu_load_ok: bool,
    pub thermal_ok: bool,
    pub disk_ok: bool,
}
