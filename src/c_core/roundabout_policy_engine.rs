//! roundabout_policy_engine: Applies Roundabout-style policy to quantum intervention.
//!
//! - Decides how aggressive DAX should be.
//! - Uses stability scores, session history, and config profiles.

use crate::runtime::quantum_dax_context::QuantumDaxContext;
use super::quantum_session_manager::{QuantumSessionId, QuantumSession};
use super::stability_scoring::StabilityScore;

#[derive(Clone, Debug)]
pub enum RoundaboutDecision {
    SafeObserve,
    LightCorrection,
    ParameterTuning,
    PauseAndMeasure,
    AggressiveIntervention,
}

pub struct RoundaboutPolicyEngine {
    ctx: QuantumDaxContext,
}

impl RoundaboutPolicyEngine {
    pub fn new(ctx: QuantumDaxContext) -> Self {
        Self { ctx }
    }

    pub fn decide(
        &mut self,
        session_id: QuantumSessionId,
        score: &StabilityScore,
    ) -> RoundaboutDecision {
        let profile = self.ctx.config().roundabout_profile();

        let decision = match profile.as_str() {
            "safe" => self.decide_safe(score),
            "balanced" => self.decide_balanced(score),
            "aggressive" => self.decide_aggressive(score),
            _ => self.decide_balanced(score),
        };

        self.ctx.logger().info(&format!(
            "[RoundaboutPolicyEngine] Session {:?} :: StabilityIndex={:.3} :: Decision={:?}",
            session_id, score.stability_index, decision
        ));

        decision
    }

    fn decide_safe(&self, score: &StabilityScore) -> RoundaboutDecision {
        if score.stability_index > 0.8 {
            RoundaboutDecision::SafeObserve
        } else if score.stability_index > 0.6 {
            RoundaboutDecision::LightCorrection
        } else {
            RoundaboutDecision::PauseAndMeasure
        }
    }

    fn decide_balanced(&self, score: &StabilityScore) -> RoundaboutDecision {
        if score.stability_index > 0.85 {
            RoundaboutDecision::SafeObserve
        } else if score.stability_index > 0.7 {
            RoundaboutDecision::LightCorrection
        } else if score.stability_index > 0.5 {
            RoundaboutDecision::ParameterTuning
        } else {
            RoundaboutDecision::AggressiveIntervention
        }
    }

    fn decide_aggressive(&self, score: &StabilityScore) -> RoundaboutDecision {
        if score.stability_index > 0.9 {
            RoundaboutDecision::SafeObserve
        } else if score.stability_index > 0.7 {
            RoundaboutDecision::ParameterTuning
        } else {
            RoundaboutDecision::AggressiveIntervention
        }
    }

    /// Optional: use full session history to refine decisions.
    pub fn refine_with_history(&self, _session: &QuantumSession, decision: RoundaboutDecision) -> RoundaboutDecision {
        // TODO: look at past scores, drift trends, etc.
        decision
    }
}
