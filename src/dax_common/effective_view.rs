//! effective_view: Stable snapshots of temporal behavior.
//!
//! Quantum: circuit effective views.
//! CPU/GPU: stable execution windows.

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct EffectiveViewId(pub u64);

#[derive(Clone, Debug)]
pub struct EffectiveView {
    pub id: EffectiveViewId,
    pub label: String,
    pub depth: u32,
    pub stability_index: f64,
}

impl EffectiveView {
    pub fn new(id: u64, label: &str, depth: u32, stability_index: f64) -> Self {
        Self {
            id: EffectiveViewId(id),
            label: label.to_string(),
            depth,
            stability_index,
        }
    }
}
