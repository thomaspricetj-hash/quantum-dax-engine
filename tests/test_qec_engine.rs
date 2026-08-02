use quantum_dax_engine::q_core::qec_dax_engine::{QecDaxEngine, QecAction};
use quantum_dax_engine::q_core::qubit_drift_monitor::{DriftEvent, DriftKind};
use quantum_dax_engine::dax_common::delta_packets::DeltaStream;

#[test]
fn test_qec_no_drift_no_action() {
    let engine = QecDaxEngine::new();
    let drift_events = vec![];
    let deltas = DeltaStream::new();

    let action = engine.decide(&drift_events, &deltas);
    assert!(matches!(action, QecAction::None));
}

#[test]
fn test_qec_with_drift_correction() {
    let engine = QecDaxEngine::new();

    let drift_events = vec![
        DriftEvent { qubit_id: 1u32.into(), magnitude: 0.3, kind: DriftKind::Amplitude }
    ];

    let deltas = DeltaStream::new();

    let action = engine.decide(&drift_events, &deltas);

    match action {
        QecAction::ApplyCorrection { qubit_ids } => {
            assert_eq!(qubit_ids.len(), 1);
            assert_eq!(qubit_ids[0], 1u32.into());
        }
        _ => panic!("Expected correction"),
    }
}
