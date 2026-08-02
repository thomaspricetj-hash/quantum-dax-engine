//! quantum_session_manager: Manages sessions, runs, and attached scores.
//!
//! - Each session represents a logical quantum experiment or workload.
//! - Tracks labels, scores, and metadata.

use crate::runtime::quantum_dax_context::QuantumDaxContext;
use super::stability_scoring::StabilityScore;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct QuantumSessionId(pub u64);

#[derive(Clone, Debug)]
pub struct QuantumSession {
    pub id: QuantumSessionId,
    pub label: String,
    pub scores: Vec<StabilityScore>,
}

pub struct QuantumSessionManager {
    ctx: QuantumDaxContext,
    next_id: u64,
    sessions: Vec<QuantumSession>,
}

impl QuantumSessionManager {
    pub fn new(ctx: QuantumDaxContext) -> Self {
        Self {
            ctx,
            next_id: 1,
            sessions: Vec::new(),
        }
    }

    pub fn start_session(&mut self, label: &str) -> QuantumSessionId {
        let id = QuantumSessionId(self.next_id);
        self.next_id += 1;

        let session = QuantumSession {
            id,
            label: label.to_string(),
            scores: Vec::new(),
        };

        self.ctx.logger().info(&format!(
            "[QuantumSessionManager] Starting session {:?} ({})",
            id, label
        ));

        self.sessions.push(session);
        id
    }

    pub fn attach_score(&mut self, session_id: QuantumSessionId, score: StabilityScore) {
        if let Some(session) = self.sessions.iter_mut().find(|s| s.id == session_id) {
            session.scores.push(score);
        } else {
            self.ctx.logger().warn(&format!(
                "[QuantumSessionManager] Tried to attach score to unknown session {:?}",
                session_id
            ));
        }
    }

    pub fn get_session(&self, session_id: QuantumSessionId) -> Option<&QuantumSession> {
        self.sessions.iter().find(|s| s.id == session_id)
    }
}
