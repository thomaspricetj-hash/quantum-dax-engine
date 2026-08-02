//! interface: Bridges Quantum-DAX-Engine to external quantum backends and config.
//!
//! Contains:
//! - Qiskit adapter
//! - Cirq adapter
//! - Hardware API abstraction
//! - Telemetry + logging
//! - Config profiles (safe/balanced/aggressive)

pub mod qiskit_adapter;
pub mod cirq_adapter;
pub mod hardware_api;
pub mod telemetry;
pub mod config_profile;

pub use qiskit_adapter::QiskitBackend;
pub use cirq_adapter::CirqBackend;
pub use hardware_api::{QuantumHardwareBackend, QuantumRunResult};
pub use telemetry::{TelemetryEvent, TelemetrySink};
pub use config_profile::{ConfigProfile, RoundaboutProfile};
