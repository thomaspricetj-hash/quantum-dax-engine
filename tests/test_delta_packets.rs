//! delta_packets: Core delta-state representation.
//!
//! Used to encode temporal changes in qubits, gates, circuits, CPU/GPU state.

use std::time::Duration;

#[derive(Clone, Debug)]
pub enum DeltaKind {
    QubitAmplitude,
    QubitPhase,
    GateParameter,
    CircuitDepth,
    ThermalDrift,
    PowerDrift,
}

#[derive(Clone, Debug)]
pub struct DeltaPacket {
    pub kind: DeltaKind,
    pub magnitude: f64,
    pub timestamp_ns: u64,
    pub metadata: Option<String>,
}

#[derive(Default, Clone, Debug)]
pub struct DeltaStream {
    pub packets: Vec<DeltaPacket>,
}

impl DeltaStream {
    pub fn new() -> Self {
        Self { packets: Vec::new() }
    }

    pub fn push(&mut self, packet: DeltaPacket) {
        self.packets.push(packet);
    }

    pub fn len(&self) -> usize {
        self.packets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.packets.is_empty()
    }

    /// TIME-BASED WINDOW (this is what the tests call)
    pub fn window(&self, duration: Duration, now_ns: u64) -> Vec<DeltaPacket> {
        let cutoff = now_ns.saturating_sub(duration.as_nanos() as u64);
        self.packets
            .iter()
            .cloned()
            .filter(|p| p.timestamp_ns >= cutoff)
            .collect()
    }

    /// COUNT-BASED WINDOW (engine convenience API)
    pub fn window_count(&self, size: usize) -> Vec<DeltaPacket> {
        if self.packets.is_empty() {
            return Vec::new();
        }

        let len = self.packets.len();
        let start = len.saturating_sub(size);
        self.packets[start..].to_vec()
    }
}
