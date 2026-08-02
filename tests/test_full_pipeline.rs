use quantum_dax_engine::runtime::engine_bootstrap::QuantumDaxEngine;
use quantum_dax_engine::interface::hardware_api::{QuantumHardwareBackend, QuantumRunResult};
use quantum_dax_engine::interface::config_profile::ConfigProfile;
use quantum_dax_engine::q_core::circuit_effective_view::CircuitEffectiveView;

struct FullPipelineBackend;

impl QuantumHardwareBackend for FullPipelineBackend {
    fn name(&self) -> &str {
        "FullPipelineBackend"
    }

    fn run_circuit(&self, _view: &CircuitEffectiveView) -> QuantumRunResult {
        QuantumRunResult {
            success: true,
            raw_data: vec![0.1, 0.9],
            notes: "full pipeline".to_string(),
        }
    }
}

#[test]
fn test_full_pipeline() {
    let config = ConfigProfile::balanced();
    let backend = FullPipelineBackend;

    let mut engine = QuantumDaxEngine::new(config, backend);

    let session_id = engine.run_circuit("full_pipeline", 15, 4);

    assert!(session_id.0 > 0);

    let logs = engine.ctx.logger().drain();
    assert!(!logs.is_empty());
}
