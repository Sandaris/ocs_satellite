use crate::common::*;
use parking_lot::RwLock;
use std::collections::VecDeque;

/// Telemetry receiver - decodes packets and detects missing data
pub struct TelemetryReceiver {
    last_sequence: RwLock<u64>,
    consecutive_misses: RwLock<u64>,
    received_packets: RwLock<VecDeque<DataPacket>>,
    loss_of_contact_active: RwLock<bool>,
}

impl TelemetryReceiver {
    pub fn new() -> Self {
        Self {
            last_sequence: RwLock::new(0),
            consecutive_misses: RwLock::new(0),
            received_packets: RwLock::new(VecDeque::new()),
            loss_of_contact_active: RwLock::new(false),
        }
    }

    /// Receive and decode a packet
    /// Returns true if successful, false if packet is corrupted or missing
    pub fn decode_packet(&self, packet: DataPacket, now_us: u64) -> Result<(u64, u64), String> {
        // Simulate decoding with 1-3ms latency
        let decode_delay_us = 1000 + (rand::random::<u64>() % 2000);
        let _decode_finish_us = now_us + decode_delay_us;

        // Check deadline: must decode within 3000 µs (3ms)
        if decode_delay_us > 3000 {
            return Err("Decode deadline missed (>3ms)".to_string());
        }

        let seq_num = packet.packet_id;
        let expected_seq = *self.last_sequence.read() + 1;

        if seq_num != expected_seq {
            // Missing packet(s)
            let gap = if seq_num > expected_seq {
                seq_num - expected_seq
            } else {
                0
            };

            let mut consecutive = self.consecutive_misses.write();
            *consecutive += gap;

            if *consecutive >= 3 {
                // Loss of contact!
                let mut loc = self.loss_of_contact_active.write();
                *loc = true;
                return Err(format!("Loss of contact: {} consecutive misses", consecutive));
            }
        } else {
            // Packet received successfully
            let mut consecutive = self.consecutive_misses.write();
            *consecutive = 0;

            let mut loc = self.loss_of_contact_active.write();
            *loc = false;
        }

        *self.last_sequence.write() = seq_num;
        
        let reception_latency_us = now_us - packet.created_us;
        let reception_drift_us = 0; // Would compare to expected arrival time

        self.received_packets.write().push_back(packet);
        Ok((reception_latency_us, reception_drift_us))
    }

    /// Check if loss of contact is active
    pub fn is_loss_of_contact(&self) -> bool {
        *self.loss_of_contact_active.read()
    }

    /// Get consecutive miss count
    pub fn consecutive_misses(&self) -> u64 {
        *self.consecutive_misses.read()
    }

    /// Drain all received packets
    pub fn drain_all(&self) -> Vec<DataPacket> {
        self.received_packets.write().drain(..).collect()
    }
}

impl Default for TelemetryReceiver {
    fn default() -> Self {
        Self::new()
    }
}

/// Resend request manager
pub struct ResendManager {
    pending_requests: RwLock<Vec<u64>>,  // Sequence numbers to request
    max_retries: u64,
}

impl ResendManager {
    pub fn new() -> Self {
        Self {
            pending_requests: RwLock::new(Vec::new()),
            max_retries: 3,
        }
    }

    /// Request resend of packet sequence
    pub fn request_resend(&self, seq_num: u64) {
        let mut reqs = self.pending_requests.write();
        if !reqs.contains(&seq_num) {
            reqs.push(seq_num);
        }
    }

    /// Get next resend request
    pub fn next_request(&self) -> Option<u64> {
        self.pending_requests.write().pop()
    }

    /// Clear all pending requests
    pub fn clear(&self) {
        self.pending_requests.write().clear();
    }
}

impl Default for ResendManager {
    fn default() -> Self {
        Self::new()
    }
}
