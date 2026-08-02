//! dax_common: Shared DAX primitives for CPU/GPU/Quantum engines.
//!
//! Contains:
//! - Delta packets
//! - PTS mapping
//! - BD3D + BitDrop_v2 compression
//! - Drift physics
//! - Rollback pruning
//! - Effective views
//! - Semantic Roundabout Router

pub mod delta_packets;
pub mod pts_mapping;
pub mod bd3d_bitdrop;
pub mod drift_physics;
pub mod rollback_pruning;
pub mod effective_view;
pub mod semantic_roundabout_router;

pub use delta_packets::{DeltaPacket, DeltaStream};
pub use pts_mapping::{PatternTagSignature, PtsMapper};
pub use bd3d_bitdrop::{Bd3dCompressor, CompressedHistory};
pub use drift_physics::{DriftMetrics, DriftModel};
pub use rollback_pruning::{PruneDecision, RollbackPruner};
pub use effective_view::{EffectiveViewId, EffectiveView};
pub use semantic_roundabout_router::{
    SemanticRoundaboutRouter,
    RoundaboutRoute,
    RoundaboutZone,
};