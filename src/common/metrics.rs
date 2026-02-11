use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use parking_lot::RwLock;
use std::sync::Arc;

/// Per-task real-time metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskMetrics {
    pub task_name: String,
    pub total_executions: u64,
    pub missed_deadlines: u64,
    pub avg_drift_us: u64,
    pub max_drift_us: u64,
    pub min_drift_us: u64,
    pub avg_jitter_us: u64,
    pub max_jitter_us: u64,
    pub avg_latency_us: u64,
    pub max_latency_us: u64,
    pub deadline_miss_streak: u64,
}

impl Default for TaskMetrics {
    fn default() -> Self {
        Self {
            task_name: String::new(),
            total_executions: 0,
            missed_deadlines: 0,
            avg_drift_us: 0,
            max_drift_us: 0,
            min_drift_us: u64::MAX,
            avg_jitter_us: 0,
            max_jitter_us: 0,
            avg_latency_us: 0,
            max_latency_us: 0,
            deadline_miss_streak: 0,
        }
    }
}

/// System-wide metrics (satellite side)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SatelliteMetrics {
    pub simulation_time_us: u64,
    
    // Per-task metrics
    pub task_metrics: HashMap<String, TaskMetrics>,
    
    // Buffer metrics
    pub buffer_samples_dropped: u64,
    pub buffer_current_fill: f32,   // 0.0 to 1.0
    pub buffer_max_fill: f32,
    pub degraded_mode_active: bool,
    pub degraded_mode_triggers: u64,
    
    // CPU metrics
    pub total_active_us: u64,
    pub total_idle_us: u64,
    pub cpu_utilization_percent: f32,
    
    // Downlink metrics
    pub packets_created: u64,
    pub packets_transmitted: u64,
    pub packets_failed: u64,
    pub avg_tx_queue_latency_us: u64,
    pub max_tx_queue_latency_us: u64,
    
    // Fault metrics
    pub faults_injected: u64,
    pub faults_recovered: u64,
    pub avg_recovery_time_us: u64,
    pub max_recovery_time_us: u64,
    pub mission_abort_triggered: bool,
    
    // Safety alerts
    pub safety_alerts: u64,
    pub thermal_miss_streak: u64,
    pub thermal_critical_alert_triggered: bool,
    
    // Visibility window
    pub visibility_windows_detected: u64,
    pub visibility_init_deadline_misses: u64,
    pub visibility_prepare_deadline_misses: u64,
}

impl Default for SatelliteMetrics {
    fn default() -> Self {
        Self {
            simulation_time_us: 0,
            task_metrics: HashMap::new(),
            buffer_samples_dropped: 0,
            buffer_current_fill: 0.0,
            buffer_max_fill: 0.0,
            degraded_mode_active: false,
            degraded_mode_triggers: 0,
            total_active_us: 0,
            total_idle_us: 0,
            cpu_utilization_percent: 0.0,
            packets_created: 0,
            packets_transmitted: 0,
            packets_failed: 0,
            avg_tx_queue_latency_us: 0,
            max_tx_queue_latency_us: 0,
            faults_injected: 0,
            faults_recovered: 0,
            avg_recovery_time_us: 0,
            max_recovery_time_us: 0,
            mission_abort_triggered: false,
            safety_alerts: 0,
            thermal_miss_streak: 0,
            thermal_critical_alert_triggered: false,
            visibility_windows_detected: 0,
            visibility_init_deadline_misses: 0,
            visibility_prepare_deadline_misses: 0,
        }
    }
}

/// System-wide metrics (GCS side)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GcsMetrics {
    pub simulation_time_us: u64,
    
    // Telemetry reception
    pub packets_received: u64,
    pub packets_lost: u64,
    pub packets_corrupted: u64,
    pub avg_reception_latency_us: u64,
    pub max_reception_latency_us: u64,
    pub avg_reception_drift_us: u64,
    pub max_reception_drift_us: u64,
    pub loss_of_contact_events: u64,
    
    // Decoding
    pub decode_deadline_misses: u64,      // > 3ms
    pub avg_decode_latency_us: u64,
    pub max_decode_latency_us: u64,
    
    // Resend requests
    pub resend_requests: u64,
    pub resend_failures: u64,
    
    // Command scheduling
    pub commands_scheduled: u64,
    pub commands_accepted: u64,
    pub commands_rejected: u64,
    pub urgent_commands_on_time: u64,
    pub urgent_commands_late: u64,
    pub avg_urgent_dispatch_delay_us: u64,
    
    // Safety interlocks
    pub interlocks_triggered: u64,
    pub commands_blocked: u64,
    pub avg_interlock_latency_us: u64,
    pub max_interlock_latency_us: u64,
    pub critical_ground_alerts: u64,
}

impl Default for GcsMetrics {
    fn default() -> Self {
        Self {
            simulation_time_us: 0,
            packets_received: 0,
            packets_lost: 0,
            packets_corrupted: 0,
            avg_reception_latency_us: 0,
            max_reception_latency_us: 0,
            avg_reception_drift_us: 0,
            max_reception_drift_us: 0,
            loss_of_contact_events: 0,
            decode_deadline_misses: 0,
            avg_decode_latency_us: 0,
            max_decode_latency_us: 0,
            resend_requests: 0,
            resend_failures: 0,
            commands_scheduled: 0,
            commands_accepted: 0,
            commands_rejected: 0,
            urgent_commands_on_time: 0,
            urgent_commands_late: 0,
            avg_urgent_dispatch_delay_us: 0,
            interlocks_triggered: 0,
            commands_blocked: 0,
            avg_interlock_latency_us: 0,
            max_interlock_latency_us: 0,
            critical_ground_alerts: 0,
        }
    }
}

/// Thread-safe metrics aggregator
pub struct MetricsCollector {
    satellite: Arc<RwLock<SatelliteMetrics>>,
    gcs: Arc<RwLock<GcsMetrics>>,
}

impl MetricsCollector {
    pub fn new() -> Self {
        Self {
            satellite: Arc::new(RwLock::new(SatelliteMetrics::default())),
            gcs: Arc::new(RwLock::new(GcsMetrics::default())),
        }
    }

    pub fn satellite(&self) -> Arc<RwLock<SatelliteMetrics>> {
        Arc::clone(&self.satellite)
    }

    pub fn gcs(&self) -> Arc<RwLock<GcsMetrics>> {
        Arc::clone(&self.gcs)
    }

    pub fn update_task_metrics(
        &self,
        task_name: &str,
        drift_us: u64,
        jitter_us: u64,
        latency_us: u64,
        missed_deadline: bool,
    ) {
        let mut metrics = self.satellite.write();
        let task_metric = metrics
            .task_metrics
            .entry(task_name.to_string())
            .or_insert_with(|| {
                TaskMetrics {
                    task_name: task_name.to_string(),
                    ..Default::default()
                }
            });

        task_metric.total_executions += 1;
        
        // Update drift
        if task_metric.total_executions == 1 {
            task_metric.avg_drift_us = drift_us;
        } else {
            task_metric.avg_drift_us = 
                (task_metric.avg_drift_us * (task_metric.total_executions - 1) + drift_us)
                / task_metric.total_executions;
        }
        task_metric.max_drift_us = task_metric.max_drift_us.max(drift_us);
        task_metric.min_drift_us = task_metric.min_drift_us.min(drift_us);

        // Update jitter
        if task_metric.total_executions == 1 {
            task_metric.avg_jitter_us = jitter_us;
        } else {
            task_metric.avg_jitter_us = 
                (task_metric.avg_jitter_us * (task_metric.total_executions - 1) + jitter_us)
                / task_metric.total_executions;
        }
        task_metric.max_jitter_us = task_metric.max_jitter_us.max(jitter_us);

        // Update latency
        if task_metric.total_executions == 1 {
            task_metric.avg_latency_us = latency_us;
        } else {
            task_metric.avg_latency_us = 
                (task_metric.avg_latency_us * (task_metric.total_executions - 1) + latency_us)
                / task_metric.total_executions;
        }
        task_metric.max_latency_us = task_metric.max_latency_us.max(latency_us);

        // Track deadline misses
        if missed_deadline {
            task_metric.missed_deadlines += 1;
            task_metric.deadline_miss_streak += 1;
        } else {
            task_metric.deadline_miss_streak = 0;
        }
    }

    pub fn report_satellite(&self) -> String {
        let metrics = self.satellite.read();
        let mut report = String::new();
        
        report.push_str("\n╔══════════════════════════════════════════════════════════════╗\n");
        report.push_str("║          SATELLITE OCS - REAL-TIME METRICS REPORT            ║\n");
        report.push_str("╚══════════════════════════════════════════════════════════════╝\n\n");

        report.push_str(&format!("Simulation Runtime: {:.3} seconds\n\n", metrics.simulation_time_us as f64 / 1_000_000.0));

        report.push_str("┌─ PER-TASK METRICS ──────────────────────────────────────────┐\n");
        for (_, task) in &metrics.task_metrics {
            report.push_str(&format!("\n  {} Task:\n", task.task_name));
            report.push_str(&format!("    Executions:        {}\n", task.total_executions));
            report.push_str(&format!("    Missed Deadlines:  {} ({:.1}%)\n", 
                task.missed_deadlines,
                if task.total_executions > 0 {
                    (task.missed_deadlines as f64 / task.total_executions as f64) * 100.0
                } else {
                    0.0
                }
            ));
            report.push_str(&format!("    Drift: avg={} µs, max={} µs, min={} µs\n", 
                task.avg_drift_us, task.max_drift_us, task.min_drift_us));
            report.push_str(&format!("    Jitter: avg={} µs, max={} µs\n", 
                task.avg_jitter_us, task.max_jitter_us));
            report.push_str(&format!("    Latency: avg={} µs, max={} µs\n", 
                task.avg_latency_us, task.max_latency_us));
        }

        report.push_str("\n┌─ BUFFER & DEGRADED MODE ────────────────────────────────────┐\n");
        report.push_str(&format!("  Samples Dropped:              {}\n", metrics.buffer_samples_dropped));
        report.push_str(&format!("  Current Buffer Fill:          {:.1}%\n", metrics.buffer_current_fill * 100.0));
        report.push_str(&format!("  Peak Buffer Fill:             {:.1}%\n", metrics.buffer_max_fill * 100.0));
        report.push_str(&format!("  Degraded Mode Active:         {}\n", metrics.degraded_mode_active));
        report.push_str(&format!("  Degraded Mode Triggers:       {}\n", metrics.degraded_mode_triggers));

        report.push_str("\n┌─ CPU UTILIZATION ───────────────────────────────────────────┐\n");
        report.push_str(&format!("  Active Time:                  {} µs\n", metrics.total_active_us));
        report.push_str(&format!("  Idle Time:                    {} µs\n", metrics.total_idle_us));
        report.push_str(&format!("  CPU Utilization:              {:.2}%\n", metrics.cpu_utilization_percent));

        report.push_str("\n┌─ DOWNLINK/TRANSMISSION ────────────────────────────────────┐\n");
        report.push_str(&format!("  Packets Created:              {}\n", metrics.packets_created));
        report.push_str(&format!("  Packets Transmitted:          {}\n", metrics.packets_transmitted));
        report.push_str(&format!("  Transmission Failures:        {}\n", metrics.packets_failed));
        report.push_str(&format!("  Avg TX Queue Latency:         {} µs\n", metrics.avg_tx_queue_latency_us));
        report.push_str(&format!("  Max TX Queue Latency:         {} µs\n", metrics.max_tx_queue_latency_us));
        report.push_str(&format!("  Visibility Windows:           {}\n", metrics.visibility_windows_detected));
        report.push_str(&format!("  Init Deadline Misses:         {}\n", metrics.visibility_init_deadline_misses));
        report.push_str(&format!("  Prepare Deadline Misses:      {}\n", metrics.visibility_prepare_deadline_misses));

        report.push_str("\n┌─ FAULT MANAGEMENT ─────────────────────────────────────────┐\n");
        report.push_str(&format!("  Faults Injected:              {}\n", metrics.faults_injected));
        report.push_str(&format!("  Faults Recovered:             {}\n", metrics.faults_recovered));
        report.push_str(&format!("  Avg Recovery Time:            {} µs\n", metrics.avg_recovery_time_us));
        report.push_str(&format!("  Max Recovery Time:            {} µs\n", metrics.max_recovery_time_us));
        report.push_str(&format!("  Mission Abort Triggered:      {}\n", metrics.mission_abort_triggered));

        report.push_str("\n┌─ SAFETY ALERTS ─────────────────────────────────────────────┐\n");
        report.push_str(&format!("  Safety Alerts Raised:         {}\n", metrics.safety_alerts));
        report.push_str(&format!("  Thermal Miss Streak:          {}\n", metrics.thermal_miss_streak));
        report.push_str(&format!("  Thermal Critical Alert:       {}\n", metrics.thermal_critical_alert_triggered));

        report.push_str("\n");
        report
    }

    pub fn report_gcs(&self) -> String {
        let metrics = self.gcs.read();
        let mut report = String::new();
        
        report.push_str("\n╔══════════════════════════════════════════════════════════════╗\n");
        report.push_str("║           GCS - REAL-TIME METRICS REPORT                    ║\n");
        report.push_str("╚══════════════════════════════════════════════════════════════╝\n\n");

        report.push_str(&format!("Simulation Runtime: {:.3} seconds\n\n", metrics.simulation_time_us as f64 / 1_000_000.0));

        report.push_str("┌─ TELEMETRY RECEPTION ───────────────────────────────────────┐\n");
        report.push_str(&format!("  Packets Received:             {}\n", metrics.packets_received));
        report.push_str(&format!("  Packets Lost:                 {}\n", metrics.packets_lost));
        report.push_str(&format!("  Packets Corrupted:            {}\n", metrics.packets_corrupted));
        report.push_str(&format!("  Packet Loss %:                {:.2}%\n", 
            if metrics.packets_received + metrics.packets_lost > 0 {
                (metrics.packets_lost as f64 / (metrics.packets_received + metrics.packets_lost) as f64) * 100.0
            } else {
                0.0
            }
        ));
        report.push_str(&format!("  Avg Reception Latency:        {} µs\n", metrics.avg_reception_latency_us));
        report.push_str(&format!("  Max Reception Latency:        {} µs\n", metrics.max_reception_latency_us));
        report.push_str(&format!("  Avg Reception Drift:          {} µs\n", metrics.avg_reception_drift_us));
        report.push_str(&format!("  Max Reception Drift:          {} µs\n", metrics.max_reception_drift_us));
        report.push_str(&format!("  Loss of Contact Events:       {}\n", metrics.loss_of_contact_events));

        report.push_str("\n┌─ DECODING ──────────────────────────────────────────────────┐\n");
        report.push_str(&format!("  Decode Deadline Misses (>3ms): {}\n", metrics.decode_deadline_misses));
        report.push_str(&format!("  Avg Decode Latency:           {} µs\n", metrics.avg_decode_latency_us));
        report.push_str(&format!("  Max Decode Latency:           {} µs\n", metrics.max_decode_latency_us));

        report.push_str("\n┌─ RESEND REQUESTS ───────────────────────────────────────────┐\n");
        report.push_str(&format!("  Resend Requests:              {}\n", metrics.resend_requests));
        report.push_str(&format!("  Resend Failures:              {}\n", metrics.resend_failures));

        report.push_str("\n┌─ COMMAND UPLINK SCHEDULING ────────────────────────────────┐\n");
        report.push_str(&format!("  Commands Scheduled:           {}\n", metrics.commands_scheduled));
        report.push_str(&format!("  Commands Accepted:            {}\n", metrics.commands_accepted));
        report.push_str(&format!("  Commands Rejected:            {}\n", metrics.commands_rejected));
        report.push_str(&format!("  Urgent Commands On Time:      {}\n", metrics.urgent_commands_on_time));
        report.push_str(&format!("  Urgent Commands Late:         {}\n", metrics.urgent_commands_late));
        report.push_str(&format!("  Avg Urgent Dispatch Delay:    {} µs\n", metrics.avg_urgent_dispatch_delay_us));

        report.push_str("\n┌─ SAFETY INTERLOCKS ─────────────────────────────────────────┐\n");
        report.push_str(&format!("  Interlocks Triggered:         {}\n", metrics.interlocks_triggered));
        report.push_str(&format!("  Commands Blocked:             {}\n", metrics.commands_blocked));
        report.push_str(&format!("  Avg Interlock Latency:        {} µs\n", metrics.avg_interlock_latency_us));
        report.push_str(&format!("  Max Interlock Latency:        {} µs\n", metrics.max_interlock_latency_us));
        report.push_str(&format!("  Critical Ground Alerts:       {}\n", metrics.critical_ground_alerts));

        report.push_str("\n");
        report
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}
