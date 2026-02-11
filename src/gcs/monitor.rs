use parking_lot::RwLock;

/// GCS monitoring and status tracking
pub struct GcsMonitor {
    backlog_samples: RwLock<u64>,
    uplink_drift: RwLock<u64>,
    downlink_jitter: RwLock<u64>,
    missed_deadlines: RwLock<u64>,
    system_load: RwLock<f32>,
    critical_alerts: RwLock<u64>,
}

impl GcsMonitor {
    pub fn new() -> Self {
        Self {
            backlog_samples: RwLock::new(0),
            uplink_drift: RwLock::new(0),
            downlink_jitter: RwLock::new(0),
            missed_deadlines: RwLock::new(0),
            system_load: RwLock::new(0.0),
            critical_alerts: RwLock::new(0),
        }
    }

    /// Update monitoring metrics
    pub fn update_metrics(
        &self,
        backlog: u64,
        drift: u64,
        jitter: u64,
        deadline_miss: bool,
        load: f32,
    ) {
        *self.backlog_samples.write() = backlog;
        *self.uplink_drift.write() = drift;
        *self.downlink_jitter.write() = jitter;
        *self.system_load.write() = load;

        if deadline_miss {
            *self.missed_deadlines.write() += 1;
        }
    }

    /// Raise a critical alert
    pub fn raise_critical_alert(&self) {
        *self.critical_alerts.write() += 1;
    }

    /// Get current monitoring state
    pub fn get_status(&self) -> (u64, u64, u64, u64, f32) {
        (
            *self.backlog_samples.read(),
            *self.uplink_drift.read(),
            *self.downlink_jitter.read(),
            *self.missed_deadlines.read(),
            *self.system_load.read(),
        )
    }

    /// Get critical alert count
    pub fn critical_alert_count(&self) -> u64 {
        *self.critical_alerts.read()
    }
}

impl Default for GcsMonitor {
    fn default() -> Self {
        Self::new()
    }
}
