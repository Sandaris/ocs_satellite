use serde::{Deserialize, Serialize};
use std::fmt;

/// Real-time task types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TaskType {
    ThermalSensor,
    RadiationSensor,
    PayloadSensor,
    Compression,
    HealthMonitoring,
    AntennaAlignment,
}

impl fmt::Display for TaskType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskType::ThermalSensor => write!(f, "ThermalSensor"),
            TaskType::RadiationSensor => write!(f, "RadiationSensor"),
            TaskType::PayloadSensor => write!(f, "PayloadSensor"),
            TaskType::Compression => write!(f, "Compression"),
            TaskType::HealthMonitoring => write!(f, "HealthMonitoring"),
            TaskType::AntennaAlignment => write!(f, "AntennaAlignment"),
        }
    }
}

/// Scheduling strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SchedulingStrategy {
    RateMonotonic,     // Shorter period = higher priority
    EarliestDeadlineFirst, // Closest deadline = higher priority
}

/// Task configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskConfig {
    pub task_type: TaskType,
    pub period_ms: u64,           // How often it runs
    pub deadline_ms: u64,         // Task must complete within this time
    pub priority: u32,            // Fixed priority (for RM)
    pub is_critical: bool,        // Can preempt lower priority tasks
    pub worst_case_exec_us: u64,  // Anticipated execution time
}

impl TaskConfig {
    pub fn thermal() -> Self {
        Self {
            task_type: TaskType::ThermalSensor,
            period_ms: 50,      // 50ms period
            deadline_ms: 50,    // Hard deadline
            priority: 3,        // Highest priority
            is_critical: true,
            worst_case_exec_us: 5000,
        }
    }

    pub fn radiation() -> Self {
        Self {
            task_type: TaskType::RadiationSensor,
            period_ms: 100,
            deadline_ms: 100,
            priority: 2,
            is_critical: false,
            worst_case_exec_us: 4000,
        }
    }

    pub fn payload() -> Self {
        Self {
            task_type: TaskType::PayloadSensor,
            period_ms: 200,
            deadline_ms: 200,
            priority: 1,
            is_critical: false,
            worst_case_exec_us: 8000,
        }
    }

    pub fn compression() -> Self {
        Self {
            task_type: TaskType::Compression,
            period_ms: 75,
            deadline_ms: 75,
            priority: 2,
            is_critical: false,
            worst_case_exec_us: 10000,
        }
    }

    pub fn health_monitoring() -> Self {
        Self {
            task_type: TaskType::HealthMonitoring,
            period_ms: 150,
            deadline_ms: 150,
            priority: 1,
            is_critical: false,
            worst_case_exec_us: 3000,
        }
    }

    pub fn antenna_alignment() -> Self {
        Self {
            task_type: TaskType::AntennaAlignment,
            period_ms: 500,
            deadline_ms: 500,
            priority: 0,
            is_critical: false,
            worst_case_exec_us: 2000,
        }
    }
}

/// Telemetry sample from sensor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetrySample {
    pub task_type: TaskType,
    pub sensor_id: u8,
    pub value: f32,                    // Sensor reading
    pub timestamp_ms: u128,            // Absolute timestamp
    
    // Real-time metrics
    pub expected_start_us: u64,        // When task should start (from beginning of simulation)
    pub actual_start_us: u64,          // When task actually started
    pub sensor_read_time_us: u64,      // Time to read sensor
    pub buffer_insert_time_us: u64,    // Time to insert into buffer after read
    pub actual_finish_us: u64,         // When task actually finished
    
    // Derived metrics
    pub drift_us: u64,                 // actual_start - expected_start
    pub latency_us: u64,               // buffer_insert - sensor_read
}

impl TelemetrySample {
    pub fn jitter_with_prev(&self, prev: &Option<TelemetrySample>) -> u64 {
        match prev {
            Some(p) => {
                if self.drift_us > p.drift_us {
                    self.drift_us - p.drift_us
                } else {
                    p.drift_us - self.drift_us
                }
            }
            None => 0,
        }
    }
}

/// Compressed/packetized data ready for transmission
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataPacket {
    pub packet_id: u64,
    pub samples: Vec<TelemetrySample>,
    pub compressed_size_bytes: usize,
    pub created_us: u64,
    pub enqueued_for_transmission_us: u64,
    pub transmission_deadline_us: u64,  // Must be sent by this time
}

/// System fault types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FaultType {
    DelayedSensor,
    CorruptedData,
    DelayedTaskExecution,
    DroppedPacket,
}

impl fmt::Display for FaultType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FaultType::DelayedSensor => write!(f, "DelayedSensor"),
            FaultType::CorruptedData => write!(f, "CorruptedData"),
            FaultType::DelayedTaskExecution => write!(f, "DelayedTaskExecution"),
            FaultType::DroppedPacket => write!(f, "DroppedPacket"),
        }
    }
}

/// Fault event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaultEvent {
    pub fault_type: FaultType,
    pub start_time_us: u64,
    pub recovery_time_us: Option<u64>,
    pub is_recovered: bool,
}

/// Command from GCS to satellite
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommandType {
    NormalPriority,
    UrgentDispatch,  // Must be handled within 2ms
}

impl fmt::Display for CommandType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommandType::NormalPriority => write!(f, "Normal"),
            CommandType::UrgentDispatch => write!(f, "Urgent"),
        }
    }
}

/// Uplink command
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpinkCommand {
    pub command_id: u64,
    pub command_type: CommandType,
    pub scheduled_time_us: u64,
    pub actual_dispatch_time_us: Option<u64>,
    pub is_accepted: bool,
    pub rejection_reason: Option<String>,
}

/// Degraded mode configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DegradedModeConfig {
    pub buffer_threshold: f32,  // Trigger when buffer > this % (default 0.8 = 80%)
    pub reduce_low_priority_freq: bool,
    pub drop_low_priority_first: bool,
    pub skip_non_critical_tasks: bool,
}

impl Default for DegradedModeConfig {
    fn default() -> Self {
        Self {
            buffer_threshold: 0.8,
            reduce_low_priority_freq: true,
            drop_low_priority_first: true,
            skip_non_critical_tasks: true,
        }
    }
}

/// Safety alert event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyAlert {
    pub alert_type: String,
    pub triggered_at_us: u64,
    pub description: String,
}

/// Communication status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommStatus {
    Nominal,
    Degraded,
    LossOfContact,
}
