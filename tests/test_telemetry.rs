use quantum_dax_engine::runtime::quantum_dax_context::QuantumDaxContext;
use quantum_dax_engine::runtime::session_logging::SessionLogger;
use quantum_dax_engine::interface::config_profile::ConfigProfile;
use quantum_dax_engine::interface::telemetry::{TelemetryEventKind, TelemetryEvent};

#[test]
fn test_telemetry_logging() {
    let ctx = QuantumDaxContext::new(ConfigProfile::safe(), SessionLogger::new());
    let mut telemetry = ctx.telemetry();

    telemetry.push(TelemetryEvent {
        kind: TelemetryEventKind::BackendRun,
        session_id: None,
        message: "test".to_string(),
    });

    let drained = telemetry.drain();
    assert_eq!(drained.len(), 1);
}
