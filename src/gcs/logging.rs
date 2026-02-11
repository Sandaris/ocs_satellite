use std::fs::OpenOptions;
use std::io::Write;
use parking_lot::Mutex;
use std::sync::Arc;

/// GCS Logger (same as in satellite/logging.rs, just re-exported for GCS)
pub struct GcsEventLogger {
    log_file: Arc<Mutex<std::fs::File>>,
}

impl GcsEventLogger {
    pub fn new(filename: &str) -> std::io::Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(filename)?;

        Ok(Self {
            log_file: Arc::new(Mutex::new(file)),
        })
    }

    /// Log telemetry reception
    pub fn log_reception(&self, now_us: u64, latency_us: u64, drift_us: u64) {
        let msg = format!(
            "[{:.3}s] TELEMETRY_RX: latency={} µs, drift={} µs",
            now_us as f64 / 1_000_000.0,
            latency_us,
            drift_us
        );
        self.write_log(&msg);
    }

    /// Log decode event
    pub fn log_decode(&self, now_us: u64, latency_us: u64, deadline_miss: bool) {
        let msg = format!(
            "[{:.3}s] DECODE: latency={} µs, deadline_miss={}",
            now_us as f64 / 1_000_000.0,
            latency_us,
            deadline_miss
        );
        self.write_log(&msg);
    }

    /// Log missing packet
    pub fn log_missing_packet(&self, now_us: u64, sequence_num: u64) {
        let msg = format!(
            "[{:.3}s] MISSING_PACKET: seq_num={}",
            now_us as f64 / 1_000_000.0,
            sequence_num
        );
        self.write_log(&msg);
    }

    /// Log loss of contact
    pub fn log_loss_of_contact(&self, now_us: u64) {
        let msg = format!(
            "[{:.3}s] ⚠️  LOSS_OF_CONTACT",
            now_us as f64 / 1_000_000.0
        );
        self.write_log(&msg);
    }

    /// Log command scheduling
    pub fn log_command(&self, now_us: u64, cmd_id: u64, cmd_type: &str, accepted: bool, reason: Option<&str>) {
        let msg = if let Some(r) = reason {
            format!(
                "[{:.3}s] COMMAND: id={}, type={}, accepted={}, reason={}",
                now_us as f64 / 1_000_000.0,
                cmd_id,
                cmd_type,
                accepted,
                r
            )
        } else {
            format!(
                "[{:.3}s] COMMAND: id={}, type={}, accepted={}",
                now_us as f64 / 1_000_000.0,
                cmd_id,
                cmd_type,
                accepted
            )
        };
        self.write_log(&msg);
    }

    /// Log interlock event
    pub fn log_interlock(&self, now_us: u64, latency_us: u64, blocked: bool) {
        let msg = format!(
            "[{:.3}s] INTERLOCK: latency={} µs, blocked={}",
            now_us as f64 / 1_000_000.0,
            latency_us,
            blocked
        );
        self.write_log(&msg);
    }

    /// Log critical ground alert
    pub fn log_critical_alert(&self, now_us: u64, reason: &str) {
        let msg = format!(
            "[{:.3}s] 🚨 CRITICAL_ALERT: {}",
            now_us as f64 / 1_000_000.0,
            reason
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
