//! cirq_adapter: Bridges Quantum-DAX to Cirq-based circuits.

use crate::interface::hardware_api::{QuantumHardwareBackend, QuantumRunResult};
use crate::q_core::circuit_effective_view::CircuitEffectiveView;

pub struct CirqBackend {
    pub endpoint: String,
}

impl CirqBackend {
    pub fn new(endpoint: &str) -> Self {
        Self {
            endpoint: endpoint.to_string(),
        }
    }
}

impl QuantumHardwareBackend for CirqBackend {
    fn name(&self) -> &str {
        "CirqBackend"
    }

    fn run_circuit(&self, view: &CircuitEffectiveView) -> QuantumRunResult {
        QuantumRunResult {
            success: true,
            raw_data: vec![],
            notes: format!("Simulated Cirq run for depth={}", view.depth),
        }
    }
}
