//! qiskit_demo: Demonstrates Quantum-DAX with a Qiskit backend.

use quantum_dax_engine::runtime::engine_bootstrap::QuantumDaxEngine;
use quantum_dax_engine::interface::qiskit_adapter::QiskitBackend;
use quantum_dax_engine::interface::config_profile::ConfigProfile;

fn main() {
    // Use balanced profile for normal operation.
    let config = ConfigProfile::balanced();

    // Qiskit backend endpoint (Python side will listen here).
    let backend = QiskitBackend::new("http://localhost:5000/qiskit");

    let mut engine = QuantumDaxEngine::new(config, backend);

    // Run a circuit with depth=12 and 3 noisy gates.
    let session_id = engine.run_circuit("qiskit_demo", 12, 3);

    println!("Session {:?} completed.", session_id);
}
