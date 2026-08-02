//! gate_stability_analyzer: Scores gate sequences for stability and risk.

#[derive(Clone, Debug)]
pub struct GateStabilityReport {
    pub risk_index: f64,
    pub depth: u32,
    pub notes: String,
}

pub struct GateStabilityAnalyzer;

impl GateStabilityAnalyzer {
    pub fn new() -> Self {
        Self
    }

    pub fn analyze(&self, depth: u32, noisy_gate_count: u32) -> GateStabilityReport {
        let risk_index = ((noisy_gate_count as f64) / (depth as f64 + 1.0)).min(1.0);

        GateStabilityReport {
            risk_index,
            depth,
            notes: format!(
                "depth={}, noisy_gates={}, risk={:.3}",
                depth, noisy_gate_count, risk_index
            ),
        }
    }
}
