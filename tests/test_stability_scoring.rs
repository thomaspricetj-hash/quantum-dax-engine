use quantum_dax_engine::runtime::quantum_dax_context::QuantumDaxContext;
use quantum_dax_engine::runtime::session_logging::SessionLogger;
use quantum_dax_engine::interface::config_profile::ConfigProfile;

use quantum_dax_engine::c_core::stability_scoring::StabilityScoringEngine;
use quantum_dax_engine::q_core::circuit_effective_view::CircuitEffectiveView;
use quantum_dax_engine::q_core::gate_stability_analyzer::GateStabilityReport;

#[test]
fn test_stability_score() {
    let ctx = QuantumDaxContext::new(ConfigProfile::balanced(), SessionLogger::new());
    let engine = StabilityScoringEngine::new(ctx);

    let view = CircuitEffectiveView::new(1, "test", 10, 0.8);
    let drift_events = vec![];
    let gate_report = GateStabilityReport {
        risk_index: 0.2,
        depth: 10,
        notes: "ok".to_string(),
    };

    let score = engine.score_run(&view, &drift_events, &gate_report);

    assert!(score.stability_index > 0.0);
    assert!(score.gate_risk == 0.2);
}
