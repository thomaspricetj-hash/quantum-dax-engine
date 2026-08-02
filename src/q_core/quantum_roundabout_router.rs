//! quantum_roundabout_router: Uses Semantic Roundabout to route circuits through zones.

use crate::dax_common::semantic_roundabout_router::{SemanticRoundaboutRouter, RoundaboutRoute};
use crate::dax_common::effective_view::EffectiveViewId;

#[derive(Clone, Debug)]
pub struct QuantumRoute {
    pub route: RoundaboutRoute,
}

pub struct QuantumRoundaboutRouter {
    router: SemanticRoundaboutRouter,
}

impl QuantumRoundaboutRouter {
    pub fn new() -> Self {
        Self {
            router: SemanticRoundaboutRouter::new(),
        }
    }

    pub fn route(&self, view_id: EffectiveViewId, stability_index: f64) -> QuantumRoute {
        QuantumRoute {
            route: self.router.route(view_id, stability_index),
        }
    }
}
