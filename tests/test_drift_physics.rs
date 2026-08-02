use quantum_dax_engine::q_core::qubit_drift_monitor::{DriftEvent, DriftKind};
use quantum_dax_engine::dax_common::drift_physics::DriftMetrics;

#[test]
fn test_drift_metrics_basic() {
    let events = vec![
        DriftEvent { qubit_id: 0u32.into(), magnitude: 0.1, kind: DriftKind::Amplitude },
        DriftEvent { qubit_id: 0u32.into(), magnitude: 0.2, kind: DriftKind::Phase },
    ];

    let metrics = DriftMetrics::from_events(&events);

    assert!(metrics.drift_score > 0.0);
    assert!(metrics.decoherence_risk > 0.0);
    assert_eq!(metrics.event_count, 2);
}
