//! telemetry_dump: Shows how to inspect telemetry after a run.

use quantum_dax_engine::runtime::engine_bootstrap::QuantumDaxEngine;
use quantum_dax_engine::interface::hardware_api::{QuantumHardwareBackend, QuantumRunResult};
use quantum_dax_engine::interface::config_profile::ConfigProfile;
use quantum_dax_engine::q_core::circuit_effective_view::CircuitEffectiveView;

struct SimpleBackend;

impl QuantumHardwareBackend for SimpleBackend {
    fn name(&self) -> &str {
        "SimpleBackend"
    }

    fn run_circuit(&self, _view: &CircuitEffectiveView) -> QuantumRunResult {
        QuantumRunResult {
            success: true,
            raw_data: vec![1.0],
            notes: "Simple backend run".to_string(),
        }
    }
}

fn main() {
    let config = ConfigProfile::safe();
    let backend = SimpleBackend;

    let mut engine = QuantumDaxEngine::new(config, backend);

    let session_id = engine.run_circuit("telemetry_demo", 10, 2);

    let telemetry = engine.ctx.telemetry().drain();

    println!("Telemetry for session {:?}:", session_id);
    for event in telemetry {
        println!("{:?}", event);
    }
}
