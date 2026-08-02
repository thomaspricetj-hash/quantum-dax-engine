//! circuit_effective_view: Stable view of a quantum circuit for DAX analysis.

use crate::dax_common::effective_view::{EffectiveView, EffectiveViewId};

#[derive(Clone, Debug)]
pub struct CircuitEffectiveView {
    pub id: EffectiveViewId,
    pub label: String,
    pub depth: u32,
    pub stability_index: f64,
}

impl CircuitEffectiveView {
    pub fn new(id: u64, label: &str, depth: u32, stability_index: f64) -> Self {
        Self {
            id: EffectiveViewId(id),
            label: label.to_string(),
            depth,
            stability_index,
        }
    }

    pub fn as_effective_view(&self) -> EffectiveView {
        EffectiveView::new(self.id.0, &self.label, self.depth, self.stability_index)
    }
}
