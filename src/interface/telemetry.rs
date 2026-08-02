//! telemetry: Structured telemetry for Quantum-DAX.
//!
//! Logs drift, stability, decoherence, corrections, and backend runs.

use crate::c_core::stability_scoring::StabilityScore;
use crate::q_core::qubit_drift_monitor::DriftEvent;
use crate::q_core::gate_stability_analyzer::GateStabilityReport;
use crate::c_core::quantum_session_manager::QuantumSessionId;

#[derive(Clone, Debug)]
pub enum TelemetryEventKind {
    Drift,
    Stability,
    GateReport,
    BackendRun,
    QecCorrection,
}

#[derive(Clone, Debug)]
pub struct TelemetryEvent {
    pub kind: TelemetryEventKind,
    pub session_id: Option<QuantumSessionId>,
    pub message: String,
}

pub struct TelemetrySink {
    events: Vec<TelemetryEvent>,
}

impl TelemetrySink {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// Allow tests and internal systems to push custom telemetry events.
    pub fn push(&mut self, event: TelemetryEvent) {
        self.events.push(event);
    }

    /// Optional helper: number of pending telemetry events.
    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn log_drift(&mut self, session_id: QuantumSessionId, events: &[DriftEvent]) {
        let msg = format!("DriftEvents={}", events.len());
        self.events.push(TelemetryEvent {
            kind: TelemetryEventKind::Drift,
            session_id: Some(session_id),
            message: msg,
        });
    }

    pub fn log_stability(&mut self, session_id: QuantumSessionId, score: &StabilityScore) {
        let msg = format!(
            "StabilityIndex={:.3}, Drift={:.3}, GateRisk={:.3}, DecoherenceRisk={:.3}",
            score.stability_index, score.drift_severity, score.gate_risk, score.decoherence_risk
        );
        self.events.push(TelemetryEvent {
            kind: TelemetryEventKind::Stability,
            session_id: Some(session_id),
            message: msg,
        });
    }

    pub fn log_gate_report(&mut self, session_id: QuantumSessionId, report: &GateStabilityReport) {
        let msg = format!("GateRisk={:.3}, Notes={}", report.risk_index, report.notes);
        self.events.push(TelemetryEvent {
            kind: TelemetryEventKind::GateReport,
            session_id: Some(session_id),
            message: msg,
        });
    }

    pub fn log_backend_run(&mut self, session_id: QuantumSessionId, backend_name: &str) {
        let msg = format!("BackendRun={}", backend_name);
        self.events.push(TelemetryEvent {
            kind: TelemetryEventKind::BackendRun,
            session_id: Some(session_id),
            message: msg,
        });
    }

    pub fn drain(&mut self) -> Vec<TelemetryEvent> {
        std::mem::take(&mut self.events)
    }
}
