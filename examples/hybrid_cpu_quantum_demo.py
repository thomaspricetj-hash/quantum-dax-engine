//! hybrid_cpu_quantum_demo: Demonstrates hybrid CPU/GPU + quantum pipeline.

use quantum_dax_engine::runtime::engine_bootstrap::QuantumDaxEngine;
use quantum_dax_engine::interface::hardware_api::{QuantumHardwareBackend, QuantumRunResult};
use quantum_dax_engine::interface::config_profile::ConfigProfile;
use quantum_dax_engine::q_core::circuit_effective_view::CircuitEffectiveView;

struct HybridBackend;

impl QuantumHardwareBackend for HybridBackend {
    fn name(&self) -> &str {
        "HybridBackend"
    }

    fn run_circuit(&self, view: &CircuitEffectiveView) -> QuantumRunResult {
        // Pretend GPU pre-processing happened here.
        println!("GPU preprocessing for depth {}", view.depth);

        QuantumRunResult {
            success: true,
            raw_data: vec![0.42],
            notes: "Hybrid pipeline run".to_string(),
        }
    }
}

fn main() {
    let config = ConfigProfile::balanced();
    let backend = HybridBackend;

    let mut engine = QuantumDaxEngine::new(config, backend);

    let session_id = engine.run_circuit("hybrid_demo", 30, 7);

    println!("Hybrid session {:?} finished.", session_id);
}
