//! safety_guardrails: Ensures Quantum-DAX doesn't over-intervene or destabilize runs.

use crate::c_core::stability_scoring::StabilityScore;
use crate::c_core::roundabout_policy_engine::RoundaboutDecision;

pub struct SafetyGuardrails;

impl SafetyGuardrails {
    pub fn new() -> Self {
        Self
    }

    pub fn clamp_decision(
        &self,
        score: &StabilityScore,
        decision: RoundaboutDecision,
    ) -> RoundaboutDecision {
        // Example: if stability is extremely low, force PauseAndMeasure instead of AggressiveIntervention.
        match decision {
            RoundaboutDecision::AggressiveIntervention if score.stability_index < 0.3 => {
                RoundaboutDecision::PauseAndMeasure
            }
            _ => decision,
        }
    }
}
