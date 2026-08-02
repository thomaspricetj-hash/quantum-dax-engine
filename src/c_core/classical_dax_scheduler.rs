//! classical_dax_scheduler: Orchestrates classical control operations around quantum timing.
//!
//! - Applies corrections, pauses, re-runs, or parameter tweaks.
//! - Ensures classical actions respect quantum coherence windows.
//! - Uses Roundabout decisions to choose safe intervention paths.

use crate::runtime::quantum_dax_context::QuantumDaxContext;
use super::roundabout_policy_engine::RoundaboutDecision;
use super::quantum_session_manager::QuantumSessionId;

#[derive(Clone, Debug)]
pub struct ScheduledAction {
    pub session_id: QuantumSessionId,
    pub action_type: ScheduledActionType,
    pub reason: String,
}

#[derive(Clone, Debug)]
pub enum ScheduledActionType {
    ApplyQecCorrection,
    AdjustGateParameters,
    PauseAndMeasure,
    ReRunWithModifiedConfig,
    LogAndObserveOnly,
}

pub struct ClassicalDaxScheduler {
    ctx: QuantumDaxContext,
    queue: Vec<ScheduledAction>,
}

impl ClassicalDaxScheduler {
    pub fn new(ctx: QuantumDaxContext) -> Self {
        Self {
            ctx,
            queue: Vec::new(),
        }
    }

    pub fn schedule(&mut self, session_id: QuantumSessionId, decision: &RoundaboutDecision) {
        let action_type = match decision {
            RoundaboutDecision::SafeObserve => ScheduledActionType::LogAndObserveOnly,
            RoundaboutDecision::LightCorrection => ScheduledActionType::ApplyQecCorrection,
            RoundaboutDecision::ParameterTuning => ScheduledActionType::AdjustGateParameters,
            RoundaboutDecision::AggressiveIntervention => ScheduledActionType::ReRunWithModifiedConfig,
            RoundaboutDecision::PauseAndMeasure => ScheduledActionType::PauseAndMeasure,
        };

        let action = ScheduledAction {
            session_id,
            action_type,
            reason: format!("Decision: {:?}", decision),
        };

        self.queue.push(action);
    }

    /// Execute all scheduled actions for this session.
    pub fn execute_pending(&mut self) {
        // FIXED: Drain into a temporary vector to avoid borrow conflicts.
        let actions: Vec<ScheduledAction> = self.queue.drain(..).collect();

        for action in actions {
            self.execute_action(action);
        }
    }

    fn execute_action(&self, action: ScheduledAction) {
        // TODO: Wire to QEC engine, gate tuner, measurement routines, etc.
        self.ctx.logger().info(&format!(
            "[ClassicalDaxScheduler] Executing action {:?} for session {:?}: {}",
            action.action_type, action.session_id, action.reason
        ));
    }
}
