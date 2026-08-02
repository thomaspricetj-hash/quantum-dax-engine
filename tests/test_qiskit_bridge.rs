use quantum_dax_engine::interface::qiskit_adapter::QiskitBackend;
use quantum_dax_engine::interface::hardware_api::QuantumHardwareBackend;
use quantum_dax_engine::q_core::circuit_effective_view::CircuitEffectiveView;

#[test]
fn test_qiskit_adapter() {
    let backend = QiskitBackend::new("http://localhost:5000/qiskit");

    let view = CircuitEffectiveView::new(1, "demo", 10, 0.8);
    let result = backend.run_circuit(&view);

    assert!(result.success);
}
