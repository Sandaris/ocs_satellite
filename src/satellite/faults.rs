use crate::common::*;
use parking_lot::RwLock;
use rand::Rng;

/// Fault injection manager
pub struct FaultInjector {
    is_active: RwLock<bool>,
    last_fault_us: RwLock<u64>,
    last_recovery_us: RwLock<Option<u64>>,
    active_faults: RwLock<Vec<FaultEvent>>,
    injection_interval_us: u64,  // 60 seconds
}

impl FaultInjector {
    pub fn new() -> Self {
        Self {
            is_active: RwLock::new(false),
            last_fault_us: RwLock::new(0),
            last_recovery_us: RwLock::new(None),
            active_faults: RwLock::new(Vec::new()),
            injection_interval_us: 60_000_000,  // 60 seconds
        }
    }

    /// Check if time to inject next fault
    pub fn should_inject(&self, now_us: u64) -> bool {
        let last = *self.last_fault_us.read();
        now_us >= last + self.injection_interval_us
    }

    /// Inject a fault
    pub fn inject(&self, now_us: u64) -> FaultType {
        let mut rng = rand::thread_rng();
        let fault_type = match rng.gen_range(0..4) {
            0 => FaultType::DelayedSensor,
            1 => FaultType::CorruptedData,
            2 => FaultType::DelayedTaskExecution,
            _ => FaultType::DroppedPacket,
        };

        let mut is_active = self.is_active.write();
        *is_active = true;

        let mut last_fault = self.last_fault_us.write();
        *last_fault = now_us;

        let mut faults = self.active_faults.write();
        faults.push(FaultEvent {
            fault_type,
            start_time_us: now_us,
            recovery_time_us: None,
            is_recovered: false,
        });

        fault_type
    }

    /// Attempt recovery
    pub fn attempt_recovery(&self, now_us: u64) -> bool {
        let mut is_active = self.is_active.write();
        
        if *is_active {
            *is_active = false;
            
            let mut last_recovery = self.last_recovery_us.write();
            *last_recovery = Some(now_us);

            // Calculate recovery time from last fault
            if let Some(fault) = self.active_faults.write().last_mut() {
                fault.recovery_time_us = Some(now_us - fault.start_time_us);
                fault.is_recovered = true;
            }

            return true;
        }
        false
    }

    /// Check if fault is currently active
    pub fn is_fault_active(&self) -> bool {
        *self.is_active.read()
    }

    /// Get recovery time of last fault (if recovered)
    pub fn last_recovery_time_us(&self) -> Option<u64> {
        self.active_faults
            .read()
            .last()
            .and_then(|f| f.recovery_time_us)
    }

    /// Get all fault events
    pub fn get_faults(&self) -> Vec<FaultEvent> {
        self.active_faults.read().clone()
    }

    /// Check if recovery time exceeds threshold (200ms = 200_000 us)
    pub fn exceeds_recovery_threshold(&self, threshold_us: u64) -> bool {
        self.active_faults
            .read()
            .iter()
            .any(|f| f.recovery_time_us.map(|rt| rt > threshold_us).unwrap_or(false))
    }
}

impl Default for FaultInjector {
    fn default() -> Self {
        Self::new()
    }
}
