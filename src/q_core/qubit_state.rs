//! qubit_state: Core qubit representation for Quantum-DAX.

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct QubitId(pub u32);

/// Allow `(0).into()` and `(1).into()` in tests and engine code.
impl From<u32> for QubitId {
    fn from(id: u32) -> Self {
        QubitId(id)
    }
}

#[derive(Clone, Debug)]
pub struct QubitState {
    pub id: QubitId,
    pub amplitude_real: f64,
    pub amplitude_imag: f64,
    pub phase: f64,
}

impl QubitState {
    pub fn new(id: u32, amplitude_real: f64, amplitude_imag: f64, phase: f64) -> Self {
        Self {
            id: QubitId(id),
            amplitude_real,
            amplitude_imag,
            phase,
        }
    }

    /// Magnitude of the complex amplitude.
    pub fn magnitude(&self) -> f64 {
        (self.amplitude_real.powi(2) + self.amplitude_imag.powi(2)).sqrt()
    }

    /// Optional helper: return amplitude as a tuple.
    pub fn amplitude(&self) -> (f64, f64) {
        (self.amplitude_real, self.amplitude_imag)
    }
}
