//! rollback_pruning: Prunes unstable histories and suggests rollback points.
//!
//! Used by QEC, gate scheduling, and Roundabout policy.

use crate::dax_common::delta_packets::DeltaStream;

#[derive(Clone, Debug)]
pub enum PruneDecision {
    Keep,
    PruneSegment { from_index: usize, to_index: usize },
    FullRollback,
}

pub struct RollbackPruner;

impl RollbackPruner {
    pub fn new() -> Self {
        Self
    }

    pub fn analyze_stream(&self, stream: &DeltaStream) -> PruneDecision {
        if stream.is_empty() {
            return PruneDecision::Keep;
        }

        // Placeholder heuristic: if too many packets, suggest pruning tail.
        let len = stream.len();
        if len > 1024 {
            PruneDecision::PruneSegment {
                from_index: len / 2,
                to_index: len - 1,
            }
        } else {
            PruneDecision::Keep
        }
    }
}
