use quantum_dax_engine::runtime::engine_bootstrap::QuantumDaxEngine;
use quantum_dax_engine::interface::hardware_api::{QuantumHardwareBackend, QuantumRunResult};
use quantum_dax_engine::interface::config_profile::ConfigProfile;
use quantum_dax_engine::q_core::circuit_effective_view::CircuitEffectiveView;

struct TestBackend;

impl QuantumHardwareBackend for TestBackend {
    fn name(&self) -> &str {
        "TestBackend"
    }

    fn run_circuit(&self, view: &CircuitEffectiveView) -> QuantumRunResult {
        QuantumRunResult {
            success: true,
            raw_data: vec![0.5],
            notes: format!("depth={}", view.depth),
        }
    }
}

#[test]
fn test_engine_backend_integration() {
    let config = ConfigProfile::safe();
    let backend = TestBackend;

    let mut engine = QuantumDaxEngine::new(config, backend);

    let session_id = engine.run_circuit("backend_test", 5, 1);

    assert!(session_id.0 > 0);
}
