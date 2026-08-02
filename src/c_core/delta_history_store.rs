//! delta_history_store: BD3D + BitDrop_v2 compressed history of quantum runs.
//!
//! - Stores drift events, gate stability, effective views.
//! - Compresses long-range histories into reversible structures.
//! - Provides data for scoring, policy, and research.

use crate::runtime::quantum_dax_context::QuantumDaxContext;
use crate::q_core::circuit_effective_view::CircuitEffectiveView;
use crate::q_core::qubit_drift_monitor::DriftEvent;
use crate::q_core::gate_stability_analyzer::GateStabilityReport;
use crate::dax_common::bd3d_bitdrop::{Bd3dCompressor, CompressedHistory};
use super::quantum_session_manager::QuantumSessionId;

pub struct DeltaHistoryStore {
    ctx: QuantumDaxContext,
    compressor: Bd3dCompressor,
    histories: Vec<SessionHistory>,
}

#[derive(Clone, Debug)]
pub struct SessionHistory {
    pub session_id: QuantumSessionId,
    pub compressed: CompressedHistory,
}

impl DeltaHistoryStore {
    pub fn new(ctx: QuantumDaxContext) -> Self {
        Self {
            ctx,
            compressor: Bd3dCompressor::new(),
            histories: Vec::new(),
        }
    }

    pub fn store_run(
        &mut self,
        session_id: QuantumSessionId,
        effective_view: &CircuitEffectiveView,
        drift_events: &[DriftEvent],
        gate_report: &GateStabilityReport,
    ) {
        let compressed = self
            .compressor
            .compress_run(effective_view, drift_events, gate_report);

        let history = SessionHistory {
            session_id,
            compressed,
        };

        self.ctx.logger().debug(&format!(
            "[DeltaHistoryStore] Storing compressed history for session {:?}",
            session_id
        ));

        self.histories.push(history);
    }

    pub fn get_histories(&self, session_id: QuantumSessionId) -> Vec<CompressedHistory> {
        self.histories
            .iter()
            .filter(|h| h.session_id == session_id)
            .map(|h| h.compressed.clone())
            .collect()
    }
}
