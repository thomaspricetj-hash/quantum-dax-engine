//! engine_bootstrap: Creates and wires the full Quantum-DAX-Engine.

use crate::runtime::quantum_dax_context::QuantumDaxContext;
use crate::runtime::session_logging::SessionLogger;
use crate::runtime::safety_guardrails::SafetyGuardrails;

use crate::interface::config_profile::ConfigProfile;
use crate::interface::hardware_api::QuantumHardwareBackend;

use crate::c_core::ClassicalCore;
use crate::q_core::{
    QubitDriftMonitor, GateStabilityAnalyzer, DecoherencePredictor, QuantumRoundaboutRouter,
    CircuitEffectiveView, QecDaxEngine,
};
use crate::c_core::quantum_session_manager::QuantumSessionId;

pub struct QuantumDaxEngine<B: QuantumHardwareBackend> {
    pub ctx: QuantumDaxContext,
    pub classical: ClassicalCore,
    pub drift_monitor: QubitDriftMonitor,
    pub gate_analyzer: GateStabilityAnalyzer,
    pub decoherence: DecoherencePredictor,
    pub qec: QecDaxEngine,
    pub q_roundabout: QuantumRoundaboutRouter,
    pub safety: SafetyGuardrails,
    pub backend: B,
}

impl<B: QuantumHardwareBackend> QuantumDaxEngine<B> {
    pub fn new(config: ConfigProfile, backend: B) -> Self {
        let logger = SessionLogger::new();
        let ctx = QuantumDaxContext::new(config, logger);

        let classical = ClassicalCore::new(ctx.clone());
        let drift_monitor = QubitDriftMonitor::new();
        let gate_analyzer = GateStabilityAnalyzer::new();
        let decoherence = DecoherencePredictor::new();
        let qec = QecDaxEngine::new();
        let q_roundabout = QuantumRoundaboutRouter::new();
        let safety = SafetyGuardrails::new();

        Self {
            ctx,
            classical,
            drift_monitor,
            gate_analyzer,
            decoherence,
            qec,
            q_roundabout,
            safety,
            backend,
        }
    }

    /// High-level entry: run a circuit through Quantum-DAX.
    pub fn run_circuit(
        &mut self,
        label: &str,
        depth: u32,
        noisy_gate_count: u32,
    ) -> QuantumSessionId {
        let session_id = self.classical.start_session(label);

        // Build effective view (placeholder stability index for now).
        let stability_index = 0.8;
        let view = CircuitEffectiveView::new(1, label, depth, stability_index);

        // Analyze gates.
        let gate_report = self.gate_analyzer.analyze(depth, noisy_gate_count);

        // Backend run.
        let result = self.backend.run_circuit(&view);
        self.ctx.logger().info(&format!(
            "[QuantumDaxEngine] Backend={} success={} notes={}",
            self.backend.name(),
            result.success,
            result.notes
        ));

        // Drift monitoring would normally use before/after qubit states; placeholder empty.
        let drift_events = Vec::new();
        let score = self
            .classical
            .record_run(session_id, &view, &drift_events, &gate_report);

        // Roundabout decision + safety clamp.
        let mut decision = self.classical.decide_intervention(session_id, &score);
        decision = self.safety.clamp_decision(&score, decision);

        // Schedule classical control.
        self.classical.schedule_control(session_id, &decision);

        // Drive hybrid pipeline.
        self.classical.drive_hybrid_pipeline(session_id);

        session_id
    }
}
