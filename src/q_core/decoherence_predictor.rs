//! decoherence_predictor: Predicts decoherence windows using drift physics.

use crate::dax_common::drift_physics::{DriftMetrics, DriftModel};

pub struct DecoherencePredictor {
    model: DriftModel,
}

impl DecoherencePredictor {
    pub fn new() -> Self {
        Self {
            model: DriftModel,
        }
    }

    pub fn predict(&self, metrics: &DriftMetrics) -> Option<f64> {
        self.model.predict_decoherence_window(metrics)
    }
}
