//! session_logging: Simple structured logger for Quantum-DAX.

use std::sync::Mutex;

#[derive(Clone)]
pub struct SessionLogger {
    inner: std::sync::Arc<Mutex<Vec<String>>>,
}

impl SessionLogger {
    pub fn new() -> Self {
        Self {
            inner: std::sync::Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn log(&self, level: &str, msg: &str) {
        let line = format!("[{}] {}", level, msg);
        {
            let mut guard = self.inner.lock().unwrap();
            guard.push(line.clone());
        }
        println!("{}", line);
    }

    pub fn info(&self, msg: &str) {
        self.log("INFO", msg);
    }

    pub fn debug(&self, msg: &str) {
        self.log("DEBUG", msg);
    }

    pub fn warn(&self, msg: &str) {
        self.log("WARN", msg);
    }

    pub fn drain(&self) -> Vec<String> {
        let mut guard = self.inner.lock().unwrap();
        std::mem::take(&mut *guard)
    }
}
