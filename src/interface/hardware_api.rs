//! hardware_api: Abstraction over real quantum hardware or simulators.

use crate::q_core::circuit_effective_view::CircuitEffectiveView;

#[derive(Clone, Debug)]
pub struct QuantumRunResult {
    pub success: bool,
    pub raw_data: Vec<f64>, // placeholder for measurement results
    pub notes: String,
}

pub trait QuantumHardwareBackend {
    fn name(&self) -> &str;
    fn run_circuit(&self, view: &CircuitEffectiveView) -> QuantumRunResult;
}
