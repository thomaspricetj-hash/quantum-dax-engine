//! qec_dax_engine: DAX-driven quantum error correction engine.

use crate::dax_common::drift_physics::DriftMetrics;
use crate::dax_common::rollback_pruning::{RollbackPruner, PruneDecision};
use crate::dax_common::delta_packets::DeltaStream;
use super::qubit_drift_monitor::DriftEvent;

#[derive(Clone, Debug)]
pub enum QecAction {
    None,
    ApplyCorrection { qubit_ids: Vec<super::qubit_state::QubitId> },
    FullRecalibration,
}

pub struct QecDaxEngine {
    pruner: RollbackPruner,
}

impl QecDaxEngine {
    pub fn new() -> Self {
        Self {
            pruner: RollbackPruner::new(),
        }
    }

    pub fn decide(
        &self,
        drift_events: &[DriftEvent],
        deltas: &DeltaStream,
    ) -> QecAction {
        let metrics = DriftMetrics::from_events(drift_events);
        let prune_decision = self.pruner.analyze_stream(deltas);

        if metrics.drift_score < 0.2 {
            return QecAction::None;
        }

        match prune_decision {
            PruneDecision::Keep => {
                let qubit_ids = drift_events.iter().map(|e| e.qubit_id).collect();
                QecAction::ApplyCorrection { qubit_ids }
            }
            PruneDecision::PruneSegment { .. } => {
                let qubit_ids = drift_events.iter().map(|e| e.qubit_id).collect();
                QecAction::ApplyCorrection { qubit_ids }
            }
            PruneDecision::FullRollback => QecAction::FullRecalibration,
        }
    }
}
