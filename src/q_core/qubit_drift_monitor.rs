//! qubit_drift_monitor: Tracks temporal drift in qubit states.

use crate::dax_common::delta_packets::{DeltaKind, DeltaPacket, DeltaStream};
use super::qubit_state::QubitState;

#[derive(Clone, Debug)]
pub struct DriftEvent {
    pub qubit_id: super::qubit_state::QubitId,
    pub magnitude: f64,
    pub kind: DriftKind,
}

#[derive(Clone, Debug)]
pub enum DriftKind {
    Amplitude,
    Phase,
}

pub struct QubitDriftMonitor {
    pub deltas: DeltaStream,
    pub events: Vec<DriftEvent>,
}

impl QubitDriftMonitor {
    pub fn new() -> Self {
        Self {
            deltas: DeltaStream::new(),
            events: Vec::new(),
        }
    }

    pub fn observe_pair(&mut self, before: &QubitState, after: &QubitState, timestamp_ns: u64) {
        let amp_before = before.magnitude();
        let amp_after = after.magnitude();
        let amp_delta = (amp_after - amp_before).abs();

        if amp_delta > 0.0 {
            self.events.push(DriftEvent {
                qubit_id: before.id,
                magnitude: amp_delta,
                kind: DriftKind::Amplitude,
            });

            self.deltas.push(DeltaPacket {
                kind: DeltaKind::QubitAmplitude,
                magnitude: amp_delta,
                timestamp_ns,
                metadata: Some(format!("qubit={:?}", before.id)),
            });
        }

        let phase_delta = (after.phase - before.phase).abs();
        if phase_delta > 0.0 {
            self.events.push(DriftEvent {
                qubit_id: before.id,
                magnitude: phase_delta,
                kind: DriftKind::Phase,
            });

            self.deltas.push(DeltaPacket {
                kind: DeltaKind::QubitPhase,
                magnitude: phase_delta,
                timestamp_ns,
                metadata: Some(format!("qubit={:?}", before.id)),
            });
        }
    }

    pub fn drain_events(&mut self) -> Vec<DriftEvent> {
        std::mem::take(&mut self.events)
    }
}
