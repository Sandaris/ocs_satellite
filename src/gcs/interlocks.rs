use crate::common::*;
use parking_lot::RwLock;

/// Safety interlock validators
pub struct SafetyInterlocks {
    satellite_in_fault: RwLock<bool>,
    satellite_degraded: RwLock<bool>,
    blocked_commands: RwLock<u64>,
}

impl SafetyInterlocks {
    pub fn new() -> Self {
        Self {
            satellite_in_fault: RwLock::new(false),
            satellite_degraded: RwLock::new(false),
            blocked_commands: RwLock::new(0),
        }
    }

    /// Set fault state
    pub fn set_fault_active(&self, active: bool) {
        *self.satellite_in_fault.write() = active;
    }

    /// Set degraded state
    pub fn set_degraded(&self, degraded: bool) {
        *self.satellite_degraded.write() = degraded;
    }

    /// Validate command - returns Ok if safe to send, Err with rejection reason if not
    pub fn validate_command(&self, cmd: &CommandType, _now_us: u64) -> Result<(), String> {
        let is_fault = *self.satellite_in_fault.read();
        let is_degraded = *self.satellite_degraded.read();

        // Certain commands are never allowed during faults
        if is_fault {
            match cmd {
                CommandType::UrgentDispatch => {
                    // Urgent commands can still go through in fault
                    return Ok(());
                }
                CommandType::NormalPriority => {
                    *self.blocked_commands.write() += 1;
                    return Err("Command blocked: satellite in fault state".to_string());
                }
            }
        }

        // Degraded mode allows urgents only
        if is_degraded {
            match cmd {
                CommandType::UrgentDispatch => {
                    return Ok(());
                }
                CommandType::NormalPriority => {
                    *self.blocked_commands.write() += 1;
                    return Err("Command blocked: satellite in degraded mode".to_string());
                }
            }
        }

        Ok(())
    }

    /// Get blocked command count
    pub fn blocked_count(&self) -> u64 {
        *self.blocked_commands.read()
    }

    /// Get satellite health state
    pub fn is_satellite_healthy(&self) -> bool {
        !*self.satellite_in_fault.read() && !*self.satellite_degraded.read()
    }
}

impl Default for SafetyInterlocks {
    fn default() -> Self {
        Self::new()
    }
}
