//! runtime: Bootstraps and runs the Quantum-DAX-Engine.
//!
//! Contains:
//! - Engine bootstrap
//! - Shared QuantumDaxContext
//! - Session logging
//! - Safety guardrails

pub mod engine_bootstrap;
pub mod quantum_dax_context;
pub mod session_logging;
pub mod safety_guardrails;

pub use engine_bootstrap::QuantumDaxEngine;
pub use quantum_dax_context::QuantumDaxContext;
