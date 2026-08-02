//! qiskit_adapter: Bridges Quantum-DAX to Qiskit-based circuits.
//!
//! This is a logical adapter; actual Qiskit integration happens in Python side.

use crate::interface::hardware_api::{QuantumHardwareBackend, QuantumRunResult};
use crate::q_core::circuit_effective_view::CircuitEffectiveView;

pub struct QiskitBackend {
    pub endpoint: String,
}

impl QiskitBackend {
    pub fn new(endpoint: &str) -> Self {
        Self {
            endpoint: endpoint.to_string(),
        }
    }
}

impl QuantumHardwareBackend for QiskitBackend {
    fn name(&self) -> &str {
        "QiskitBackend"
    }

    fn run_circuit(&self, view: &CircuitEffectiveView) -> QuantumRunResult {
        // Placeholder: real implementation would serialize `view` and send to Python/Qiskit.
        QuantumRunResult {
            success: true,
            raw_data: vec![],
            notes: format!("Simulated Qiskit run for depth={}", view.depth),
        }
    }
}
