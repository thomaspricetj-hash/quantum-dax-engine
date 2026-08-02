//! mock_backend_demo: Runs Quantum-DAX with a mock backend for testing.

use quantum_dax_engine::runtime::engine_bootstrap::QuantumDaxEngine;
use quantum_dax_engine::interface::hardware_api::{QuantumHardwareBackend, QuantumRunResult};
use quantum_dax_engine::interface::config_profile::ConfigProfile;
use quantum_dax_engine::q_core::circuit_effective_view::CircuitEffectiveView;

struct MockBackend;

impl QuantumHardwareBackend for MockBackend {
    fn name(&self) -> &str {
        "MockBackend"
    }

    fn run_circuit(&self, view: &CircuitEffectiveView) -> QuantumRunResult {
        QuantumRunResult {
            success: true,
            raw_data: vec![0.1, 0.9],
            notes: format!("Mock run for depth {}", view.depth),
        }
    }
}

fn main() {
    let config = ConfigProfile::aggressive();
    let backend = MockBackend;

    let mut engine = QuantumDaxEngine::new(config, backend);

    let session_id = engine.run_circuit("mock_backend_demo", 8, 1);

    println!("Mock session {:?} finished.", session_id);
}
