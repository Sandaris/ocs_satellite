use tokio::time::{Instant, Duration, interval};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use crossbeam_channel::Sender;
use parking_lot::Mutex;
use serde::{Serialize, Deserialize};

// --- Data Structures ---

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SatelliteStatus {
    pub battery_level: u8,
    pub altitude_km: f32,
    pub drift_us: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct TelemetryPacket {
    pub sensor_id: u8,
    pub value: f32,
    pub drift_us: u64,
    pub jitter_us: u64,      // Added: Requirement 1 & 4
    pub latency_us: u64,
    pub timestamp_ms: u128,
}

pub struct SystemMetrics {
    pub missed_deadlines: u64,
    pub cpu_utilization: f32,
    pub buffer_fill: f32,
    pub is_degraded: bool,
    pub current_drift_us: u64,
    pub current_jitter_us: u64,
    pub recovery_time_ms: u64,
}

// --- The Real-Time Engine ---

pub async fn run_satellite_engine(
    tx: Sender<TelemetryPacket>,
    metrics: Arc<Mutex<SystemMetrics>>,
    fault_active: Arc<AtomicBool>,
) {
    let mut sensor_1_timer = interval(Duration::from_millis(100));
    let start_time = Instant::now();
    let mut active_time = Duration::ZERO;
    
    // Tracking for Jitter and Recovery
    let mut last_drift_us: u64 = 0;
    let mut fault_start_time: Option<Instant> = None;

    loop {
        let scheduled_start = sensor_1_timer.tick().await;
        let actual_start = Instant::now();
        let work_start = Instant::now();

        // 1. FAULT HANDLING & RECOVERY TRACKING (Requirement 4)
        if fault_active.load(Ordering::SeqCst) {
            if fault_start_time.is_none() {
                fault_start_time = Some(Instant::now()); // Start timing the fault
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
            continue;
        } else if let Some(start) = fault_start_time {
            // Fault was just cleared! Calculate recovery time
            let recovery = start.elapsed().as_millis() as u64;
            metrics.lock().recovery_time_ms = recovery;
            fault_start_time = None;
        }

        // 2. MEASURE DRIFT & JITTER (Requirement 1 & 2)
        let drift = actual_start.duration_since(scheduled_start).as_micros() as u64;
        
        // Jitter is the variation in drift between consecutive cycles
        let jitter = if drift > last_drift_us {
            drift - last_drift_us
        } else {
            last_drift_us - drift
        };
        last_drift_us = drift;

        // 3. SENSOR ACQUISITION & LATENCY
        // Simulate "Processing" time (compression/alignment logic)
        tokio::time::sleep(Duration::from_micros(2000)).await; 
        let latency = work_start.elapsed().as_micros() as u64;

        // 4. DEADLINE ENFORCEMENT & METRICS UPDATE
        {
            let mut m = metrics.lock();
            m.current_drift_us = drift;
            m.current_jitter_us = jitter;

            // Strict Deadline: Critical sensor jitter/drift must be < 1ms (1000us)
            if drift > 1000 {
                m.missed_deadlines += 1;
            }
            
            // 5. BUFFER MANAGEMENT (Requirement 3)
            m.buffer_fill = tx.len() as f32 / 100.0; 
            m.is_degraded = m.buffer_fill > 0.8;
        }

        // 6. PACKETIZATION
        let packet = TelemetryPacket {
            sensor_id: 1,
            value: 24.5 + (drift as f32 / 1000.0),
            drift_us: drift,
            jitter_us: jitter,
            latency_us: latency,
            timestamp_ms: start_time.elapsed().as_millis(),
        };

        let _ = tx.try_send(packet);

        // 7. CPU UTILIZATION (Requirement 4: Active vs Idle)
        active_time += work_start.elapsed();
        let total_elapsed = start_time.elapsed().as_secs_f32();
        if total_elapsed > 0.0 {
            metrics.lock().cpu_utilization = (active_time.as_secs_f32() / total_elapsed) * 100.0;
        }
    }
}