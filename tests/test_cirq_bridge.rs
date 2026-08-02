use quantum_dax_engine::interface::cirq_adapter::CirqBackend;
use quantum_dax_engine::interface::hardware_api::QuantumHardwareBackend;
use quantum_dax_engine::q_core::circuit_effective_view::CircuitEffectiveView;

#[test]
fn test_cirq_adapter() {
    let backend = CirqBackend::new("http://localhost:5001/cirq");

    let view = CircuitEffectiveView::new(2, "demo2", 20, 0.7);
    let result = backend.run_circuit(&view);

    assert!(result.success);
}
