//! q_core: Quantum layer for Quantum-DAX-Engine.
//!
//! Contains:
//! - Qubit state representation
//! - Drift monitoring
//! - QEC DAX engine
//! - Gate stability analysis
//! - Decoherence prediction
//! - Quantum Roundabout routing
//! - Circuit effective views

pub mod qubit_state;
pub mod qubit_drift_monitor;
pub mod qec_dax_engine;
pub mod gate_stability_analyzer;
pub mod decoherence_predictor;
pub mod quantum_roundabout_router;
pub mod circuit_effective_view;

pub use qubit_state::{QubitId, QubitState};
pub use qubit_drift_monitor::{QubitDriftMonitor, DriftEvent};
pub use qec_dax_engine::{QecDaxEngine, QecAction};
pub use gate_stability_analyzer::{GateStabilityAnalyzer, GateStabilityReport};
pub use decoherence_predictor::DecoherencePredictor;
pub use quantum_roundabout_router::{QuantumRoundaboutRouter, QuantumRoute};
pub use circuit_effective_view::CircuitEffectiveView;
