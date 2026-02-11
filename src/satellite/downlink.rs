use crate::common::*;
use parking_lot::RwLock;
use std::sync::Arc;
use std::collections::VecDeque;

/// Visibility window manager
pub struct VisibilityWindow {
    is_open: RwLock<bool>,
    opened_at_us: RwLock<Option<u64>>,
    preparation_deadline_us: RwLock<u64>,
    transmission_deadline_us: RwLock<u64>,
}

impl VisibilityWindow {
    pub fn new() -> Self {
        Self {
            is_open: RwLock::new(false),
            opened_at_us: RwLock::new(None),
            preparation_deadline_us: RwLock::new(0),
            transmission_deadline_us: RwLock::new(0),
        }
    }

    /// Open a visibility window
    pub fn open(&self, now_us: u64) {
        let mut is_open = self.is_open.write();
        let mut opened_at = self.opened_at_us.write();
        let mut prep_deadline = self.preparation_deadline_us.write();
        let mut tx_deadline = self.transmission_deadline_us.write();

        *is_open = true;
        *opened_at = Some(now_us);
        *prep_deadline = now_us + 5_000;      // 5ms to initialize
        *tx_deadline = now_us + 30_000;       // 30ms to prepare and transmit
    }

    /// Close visibility window
    pub fn close(&self) {
        let mut is_open = self.is_open.write();
        *is_open = false;
    }

    /// Check if window is currently open
    pub fn is_open(&self) -> bool {
        *self.is_open.read()
    }

    /// Check if initialization deadline is missed
    pub fn check_init_deadline(&self, now_us: u64) -> bool {
        if !self.is_open() {
            return false;
        }
        now_us > *self.preparation_deadline_us.read()
    }

    /// Check if transmission deadline is missed
    pub fn check_tx_deadline(&self, now_us: u64) -> bool {
        if !self.is_open() {
            return false;
        }
        now_us > *self.transmission_deadline_us.read()
    }

    /// Get time until TX deadline (in microseconds)
    pub fn time_until_tx_deadline(&self, now_us: u64) -> Option<u64> {
        if !self.is_open() {
            return None;
        }
        let deadline = *self.transmission_deadline_us.read();
        if now_us >= deadline {
            Some(0)
        } else {
            Some(deadline - now_us)
        }
    }
}

impl Default for VisibilityWindow {
    fn default() -> Self {
        Self::new()
    }
}

/// Downlink transmission queue
pub struct DownlinkQueue {
    packets: RwLock<VecDeque<DataPacket>>,
    capacity: usize,
}

impl DownlinkQueue {
    pub fn new(capacity: usize) -> Self {
        Self {
            packets: RwLock::new(VecDeque::with_capacity(capacity)),
            capacity,
        }
    }

    /// Try to enqueue a packet
    pub fn enqueue(&self, packet: DataPacket) -> Result<(), DataPacket> {
        let mut packets = self.packets.write();
        if packets.len() >= self.capacity {
            return Err(packet);
        }
        packets.push_back(packet);
        Ok(())
    }

    /// Dequeue next packet
    pub fn dequeue(&self) -> Option<DataPacket> {
        self.packets.write().pop_front()
    }

    /// Get current queue length
    pub fn len(&self) -> usize {
        self.packets.read().len()
    }

    /// Get fill level (0.0 to 1.0)
    pub fn fill_level(&self) -> f32 {
        self.packets.read().len() as f32 / self.capacity as f32
    }

    /// Clear all packets
    pub fn clear(&self) {
        self.packets.write().clear();
    }
}

impl Clone for DownlinkQueue {
    fn clone(&self) -> Self {
        Self::new(self.capacity)
    }
}

/// Downlink manager
pub struct DownlinkManager {
    pub visibility_window: Arc<VisibilityWindow>,
    pub tx_queue: Arc<DownlinkQueue>,
    pub is_initialized: RwLock<bool>,
    pub packets_sent: RwLock<u64>,
}

impl DownlinkManager {
    pub fn new() -> Self {
        Self {
            visibility_window: Arc::new(VisibilityWindow::new()),
            tx_queue: Arc::new(DownlinkQueue::new(100)),
            is_initialized: RwLock::new(false),
            packets_sent: RwLock::new(0),
        }
    }

    /// Initialize downlink (must happen within 5ms of window opening)
    pub fn initialize(&self, now_us: u64) -> bool {
        if self.visibility_window.check_init_deadline(now_us) {
            return false; // Deadline missed
        }
        let mut is_init = self.is_initialized.write();
        *is_init = true;
        true
    }

    /// Try to transmit next packet
    pub fn transmit_next(&self, now_us: u64) -> Option<DataPacket> {
        if !*self.is_initialized.read() {
            return None;
        }

        if let Some(mut packet) = self.tx_queue.dequeue() {
            packet.transmission_deadline_us = now_us;
            *self.packets_sent.write() += 1;
            return Some(packet);
        }
        None
    }

    /// Reset for next visibility window
    pub fn reset(&self) {
        let mut is_init = self.is_initialized.write();
        *is_init = false;
    }
}

impl Default for DownlinkManager {
    fn default() -> Self {
        Self::new()
    }
}
