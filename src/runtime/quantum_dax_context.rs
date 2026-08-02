//! quantum_dax_context: Shared context passed through all layers.

use crate::interface::config_profile::ConfigProfile;
use crate::interface::telemetry::TelemetrySink;
use crate::runtime::session_logging::SessionLogger;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct QuantumDaxContext {
    config: Arc<ConfigProfile>,
    logger: Arc<SessionLogger>,
    telemetry: Arc<Mutex<TelemetrySink>>,
}

impl QuantumDaxContext {
    pub fn new(config: ConfigProfile, logger: SessionLogger) -> Self {
        Self {
            config: Arc::new(config),
            logger: Arc::new(logger),
            telemetry: Arc::new(Mutex::new(TelemetrySink::new())),
        }
    }

    pub fn config(&self) -> &ConfigProfile {
        &self.config
    }

    pub fn logger(&self) -> &SessionLogger {
        &self.logger
    }

    pub fn telemetry(&self) -> std::sync::MutexGuard<'_, TelemetrySink> {
        self.telemetry.lock().unwrap()
    }
}
