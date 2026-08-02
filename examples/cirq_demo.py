//! cirq_demo: Demonstrates Quantum-DAX with a Cirq backend.

use quantum_dax_engine::runtime::engine_bootstrap::QuantumDaxEngine;
use quantum_dax_engine::interface::cirq_adapter::CirqBackend;
use quantum_dax_engine::interface::config_profile::ConfigProfile;

fn main() {
    let config = ConfigProfile::safe();
    let backend = CirqBackend::new("http://localhost:5001/cirq");

    let mut engine = QuantumDaxEngine::new(config, backend);

    let session_id = engine.run_circuit("cirq_demo", 20, 5);

    println!("Cirq session {:?} finished.", session_id);
}
