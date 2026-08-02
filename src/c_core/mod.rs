//! c_core: Classical control + scheduling layer for Quantum-DAX-Engine.
//!
//! Responsibilities:
//! - Orchestrate classical control around quantum timing.
//! - Manage hybrid CPU/GPU/Quantum pipelines.
//! - Store and compress delta histories.
//! - Score stability of circuits, sessions, and runs.
//! - Apply Roundabout-style policies to quantum routing and correction.

pub mod classical_dax_scheduler;
pub mod hybrid_pipeline_manager;
pub mod delta_history_store;
pub mod stability_scoring;
pub mod quantum_session_manager;
pub mod roundabout_policy_engine;

use crate::runtime::quantum_dax_context::QuantumDaxContext;
use crate::q_core::circuit_effective_view::CircuitEffectiveView;
use crate::q_core::qubit_drift_monitor::DriftEvent;
use crate::q_core::gate_stability_analyzer::GateStabilityReport;

use classical_dax_scheduler::ClassicalDaxScheduler;
use hybrid_pipeline_manager::HybridPipelineManager;
use delta_history_store::DeltaHistoryStore;
use stability_scoring::{StabilityScore, StabilityScoringEngine};
use quantum_session_manager::{QuantumSessionId, QuantumSessionManager};
use roundabout_policy_engine::{RoundaboutPolicyEngine, RoundaboutDecision};

/// Central orchestration struct for the classical core.
pub struct ClassicalCore {
    pub scheduler: ClassicalDaxScheduler,
    pub pipeline: HybridPipelineManager,
    pub history: DeltaHistoryStore,
    pub scoring: StabilityScoringEngine,
    pub sessions: QuantumSessionManager,
    pub policy: RoundaboutPolicyEngine,
}

impl ClassicalCore {
    pub fn new(ctx: QuantumDaxContext) -> Self {
        Self {
            scheduler: ClassicalDaxScheduler::new(ctx.clone()),
            pipeline: HybridPipelineManager::new(ctx.clone()),
            history: DeltaHistoryStore::new(ctx.clone()),
            scoring: StabilityScoringEngine::new(ctx.clone()),
            sessions: QuantumSessionManager::new(ctx.clone()),
            policy: RoundaboutPolicyEngine::new(ctx),
        }
    }

    /// Register a new quantum session.
    pub fn start_session(&mut self, label: &str) -> QuantumSessionId {
        self.sessions.start_session(label)
    }

    /// Record drift + gate stability into history and scoring.
    pub fn record_run(
        &mut self,
        session_id: QuantumSessionId,
        effective_view: &CircuitEffectiveView,
        drift_events: &[DriftEvent],
        gate_report: &GateStabilityReport,
    ) -> StabilityScore {
        self.history.store_run(session_id, effective_view, drift_events, gate_report);
        let score = self.scoring.score_run(effective_view, drift_events, gate_report);
        self.sessions.attach_score(session_id, score.clone());
        score
    }

    /// Decide how aggressively to intervene based on Roundabout policy.
    pub fn decide_intervention(
        &mut self,
        session_id: QuantumSessionId,
        score: &StabilityScore,
    ) -> RoundaboutDecision {
        self.policy.decide(session_id, score)
    }

    /// Schedule classical control actions around quantum timing.
    pub fn schedule_control(
        &mut self,
        session_id: QuantumSessionId,
        decision: &RoundaboutDecision,
    ) {
        self.scheduler.schedule(session_id, decision);
    }

    /// Coordinate CPU/GPU + quantum backend for this session.
    pub fn drive_hybrid_pipeline(&mut self, session_id: QuantumSessionId) {
        self.pipeline.drive(session_id);
    }
}
