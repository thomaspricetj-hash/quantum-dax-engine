//! stability_scoring: Scores circuits, runs, and sessions for stability.
//!
//! - Uses drift physics, gate stability, and effective views.
//! - Feeds scores into Roundabout policy and scheduler.

use crate::runtime::quantum_dax_context::QuantumDaxContext;
use crate::q_core::circuit_effective_view::CircuitEffectiveView;
use crate::q_core::qubit_drift_monitor::DriftEvent;
use crate::q_core::gate_stability_analyzer::GateStabilityReport;
use crate::dax_common::drift_physics::DriftMetrics;

#[derive(Clone, Debug)]
pub struct StabilityScore {
    pub stability_index: f64,
    pub drift_severity: f64,
    pub gate_risk: f64,
    pub decoherence_risk: f64,
    pub notes: String,
}

pub struct StabilityScoringEngine {
    ctx: QuantumDaxContext,
}

impl StabilityScoringEngine {
    pub fn new(ctx: QuantumDaxContext) -> Self {
        Self { ctx }
    }

    pub fn score_run(
        &self,
        effective_view: &CircuitEffectiveView,
        drift_events: &[DriftEvent],
        gate_report: &GateStabilityReport,
    ) -> StabilityScore {
        let drift_metrics = DriftMetrics::from_events(drift_events);
        let gate_risk = gate_report.risk_index;
        let decoherence_risk = drift_metrics.decoherence_risk;

        // Example scoring logic (you can refine this):
        let stability_index = (1.0 - drift_metrics.drift_score)
            * (1.0 - gate_risk)
            * (1.0 - decoherence_risk);

        let notes = format!(
            "DriftScore={:.3}, GateRisk={:.3}, DecoherenceRisk={:.3}, CircuitDepth={}",
            drift_metrics.drift_score,
            gate_risk,
            decoherence_risk,
            effective_view.depth
        );

        self.ctx.logger().debug(&format!(
            "[StabilityScoringEngine] StabilityIndex={:.3} :: {}",
            stability_index, notes
        ));

        StabilityScore {
            stability_index,
            drift_severity: drift_metrics.drift_score,
            gate_risk,
            decoherence_risk,
            notes,
        }
    }
}
