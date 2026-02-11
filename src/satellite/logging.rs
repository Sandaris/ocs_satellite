use crate::common::*;
use std::fs::OpenOptions;
use std::io::Write;
use parking_lot::Mutex;
use std::sync::Arc;

/// Event logger for the satellite system
pub struct SatelliteLogger {
    log_file: Arc<Mutex<std::fs::File>>,
}

impl SatelliteLogger {
    pub fn new(filename: &str) -> std::io::Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(filename)?;

        Ok(Self {
            log_file: Arc::new(Mutex::new(file)),
        })
    }

    /// Log a task execution event
    pub fn log_task_execution(&self, task: &str, sample: &TelemetrySample, missed_deadline: bool) {
        let msg = format!(
            "[{:.3}s] TASK_EXECUTION: {} | drift={} µs, latency={} µs, deadline_miss={}",
            sample.timestamp_ms as f64 / 1000.0,
            task,
            sample.drift_us,
            sample.latency_us,
            missed_deadline
        );
        self.write_log(&msg);
    }

    /// Log a buffer event
    pub fn log_buffer_event(&self, event: &str, now_us: u64, fill_level: f32, dropped: u64) {
        let msg = format!(
            "[{:.3}s] BUFFER: {} | fill={:.1}%, dropped_total={}",
            now_us as f64 / 1_000_000.0,
            event,
            fill_level * 100.0,
            dropped
        );
        self.write_log(&msg);
    }

    /// Log a fault event
    pub fn log_fault(&self, fault_type: &FaultType, now_us: u64) {
        let msg = format!(
            "[{:.3}s] FAULT_INJECTED: {}",
            now_us as f64 / 1_000_000.0,
            fault_type
        );
        self.write_log(&msg);
    }

    /// Log fault recovery
    pub fn log_recovery(&self, now_us: u64, recovery_time_us: u64, exceeds_threshold: bool) {
        let msg = format!(
            "[{:.3}s] FAULT_RECOVERED: recovery_time={} µs{}",
            now_us as f64 / 1_000_000.0,
            recovery_time_us,
            if exceeds_threshold { " [EXCEEDS 200ms THRESHOLD]" } else { "" }
        );
        self.write_log(&msg);
    }

    /// Log safety alert
    pub fn log_safety_alert(&self, alert_type: &str, now_us: u64) {
        let msg = format!(
            "[{:.3}s] ⚠️  SAFETY_ALERT: {}",
            now_us as f64 / 1_000_000.0,
            alert_type
        );
        self.write_log(&msg);
    }

    /// Log degraded mode
    pub fn log_degraded_mode(&self, now_us: u64, enabled: bool) {
        let msg = format!(
            "[{:.3}s] DEGRADED_MODE: {}",
            now_us as f64 / 1_000_000.0,
            if enabled { "ENABLED" } else { "DISABLED" }
        );
        self.write_log(&msg);
    }

    /// Log downlink event
    pub fn log_downlink_event(&self, event: &str, now_us: u64) {
        let msg = format!(
            "[{:.3}s] DOWNLINK: {}",
            now_us as f64 / 1_000_000.0,
            event
        );
        self.write_log(&msg);
    }

    /// Log a generic message
    pub fn log_message(&self, message: &str) {
        self.write_log(message);
    }

    fn write_log(&self, msg: &str) {
        let mut file = self.log_file.lock();
        let _ = file.write_all((msg.to_string() + "\n").as_bytes());
    }
}
