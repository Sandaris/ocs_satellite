use crate::common::*;
use parking_lot::RwLock;
use std::collections::VecDeque;

/// Command scheduler for the GCS
pub struct CommandScheduler {
    normal_queue: RwLock<VecDeque<UpinkCommand>>,
    urgent_queue: RwLock<VecDeque<UpinkCommand>>,
    next_command_id: RwLock<u64>,
}

impl CommandScheduler {
    pub fn new() -> Self {
        Self {
            normal_queue: RwLock::new(VecDeque::new()),
            urgent_queue: RwLock::new(VecDeque::new()),
            next_command_id: RwLock::new(1),
        }
    }

    /// Schedule a command
    pub fn schedule_command(&self, cmd_type: CommandType, now_us: u64) -> u64 {
        let cmd_id = {
            let mut id = self.next_command_id.write();
            *id += 1;
            *id
        };

        let cmd = UpinkCommand {
            command_id: cmd_id,
            command_type: cmd_type.clone(),
            scheduled_time_us: now_us,
            actual_dispatch_time_us: None,
            is_accepted: false,
            rejection_reason: None,
        };

        match cmd_type {
            CommandType::UrgentDispatch => {
                self.urgent_queue.write().push_back(cmd);
            }
            CommandType::NormalPriority => {
                self.normal_queue.write().push_back(cmd);
            }
        }

        cmd_id
    }

    /// Dispatch next command
    /// For urgent commands, must be sent within 2ms
    pub fn dispatch_next(&self, now_us: u64, satellite_healthy: bool) -> Option<(u64, u64)> {
        // Urgent commands take priority
        let mut urgent = self.urgent_queue.write();
        if !urgent.is_empty() {
            if let Some(mut cmd) = urgent.pop_front() {
                let dispatch_delay_us = now_us - cmd.scheduled_time_us;
                
                // Check 2ms deadline for urgent commands
                if dispatch_delay_us > 2000 {
                    // Late dispatch
                    return Some((cmd.command_id, dispatch_delay_us));
                }

                cmd.actual_dispatch_time_us = Some(now_us);
                cmd.is_accepted = satellite_healthy;
                
                return Some((cmd.command_id, dispatch_delay_us));
            }
        }

        // Otherwise try normal queue
        let mut normal = self.normal_queue.write();
        if !normal.is_empty() {
            if let Some(mut cmd) = normal.pop_front() {
                let dispatch_delay_us = now_us - cmd.scheduled_time_us;
                cmd.actual_dispatch_time_us = Some(now_us);
                cmd.is_accepted = satellite_healthy;
                
                return Some((cmd.command_id, dispatch_delay_us));
            }
        }

        None
    }

    /// Get pending command count
    pub fn pending_count(&self) -> usize {
        self.urgent_queue.read().len() + self.normal_queue.read().len()
    }

    /// Clear all pending commands
    pub fn clear(&self) {
        self.normal_queue.write().clear();
        self.urgent_queue.write().clear();
    }
}

impl Default for CommandScheduler {
    fn default() -> Self {
        Self::new()
    }
}
