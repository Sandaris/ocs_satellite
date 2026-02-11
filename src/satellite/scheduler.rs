use crate::common::*;
use parking_lot::RwLock;
use std::collections::BTreeMap;

/// Real-time scheduler supporting RM and EDF strategies
pub struct RealTimeScheduler {
    tasks: Vec<TaskConfig>,
    strategy: SchedulingStrategy,
    next_release_times: RwLock<Vec<u64>>,  // next_release_time for each task
    last_scheduled: RwLock<Option<usize>>,  // last task that ran
    preemption_enabled: bool,
}

impl RealTimeScheduler {
    pub fn new(strategy: SchedulingStrategy, tasks: Vec<TaskConfig>) -> Self {
        let next_release = vec![0u64; tasks.len()];
        
        Self {
            tasks,
            strategy,
            next_release_times: RwLock::new(next_release),
            last_scheduled: RwLock::new(None),
            preemption_enabled: true,
        }
    }

    /// Get the next scheduled task index to run
    /// Returns (task_index, is_preemption, expected_start_us)
    pub fn next_task(&self, now_us: u64) -> Option<(usize, bool, u64)> {
        let next_release = self.next_release_times.read();
        let mut ready_tasks: Vec<(usize, u64)> = Vec::new();

        // Find all ready tasks (now >= next_release_time)
        for (idx, &next_time) in next_release.iter().enumerate() {
            if now_us >= next_time {
                ready_tasks.push((idx, next_time));
            }
        }

        if ready_tasks.is_empty() {
            return None;
        }

        // Check for thermal preemption opportunity
        let mut selected_idx = ready_tasks[0].0;
        let mut is_preempting = false;

        if self.preemption_enabled {
            for &(idx, _) in &ready_tasks {
                if self.tasks[idx].is_critical {
                    selected_idx = idx;
                    if let Some(last) = *self.last_scheduled.read() {
                        if last != idx && !self.tasks[last].is_critical {
                            is_preempting = true;
                        }
                    }
                    break;
                }
            }
        }

        // If no preemption happened, use the strategy to select
        if !is_preempting {
            selected_idx = match self.strategy {
                SchedulingStrategy::RateMonotonic => {
                    // Higher priority number = higher priority
                    ready_tasks
                        .into_iter()
                        .max_by_key(|(idx, _)| self.tasks[*idx].priority)
                        .map(|(idx, _)| idx)
                        .unwrap()
                }
                SchedulingStrategy::EarliestDeadlineFirst => {
                    // EDF: earliest deadline
                    ready_tasks
                        .into_iter()
                        .min_by_key(|(idx, release_time)| {
                            // deadline = release_time + deadline_ms
                            *release_time + (self.tasks[*idx].deadline_ms as u64 * 1000)
                        })
                        .map(|(idx, _)| idx)
                        .unwrap()
                }
            };
        }

        let expected_start = next_release[selected_idx];
        Some((selected_idx, is_preempting, expected_start))
    }

    /// Mark task as completed; calculate next release
    pub fn task_completed(&self, task_idx: usize, now_us: u64) {
        let mut next_release = self.next_release_times.write();
        let period_us = (self.tasks[task_idx].period_ms * 1000) as u64;
        next_release[task_idx] = now_us + period_us;

        *self.last_scheduled.write() = Some(task_idx);
    }

    /// Get task configuration
    pub fn get_task(&self, idx: usize) -> Option<&TaskConfig> {
        self.tasks.get(idx)
    }

    /// Get all tasks
    pub fn get_tasks(&self) -> &[TaskConfig] {
        &self.tasks
    }

    pub fn task_count(&self) -> usize {
        self.tasks.len()
    }
}

/// CPU scheduler state tracker
pub struct SchedulerMetrics {
    pub total_context_switches: u64,
    pub preemptions_triggered: u64,
    pub deadline_violations: BTreeMap<String, u64>,
    pub task_active_us: Vec<u64>,
}

impl SchedulerMetrics {
    pub fn new(task_count: usize) -> Self {
        Self {
            total_context_switches: 0,
            preemptions_triggered: 0,
            deadline_violations: BTreeMap::new(),
            task_active_us: vec![0u64; task_count],
        }
    }
}
