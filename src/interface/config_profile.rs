//! config_profile: Profiles for how aggressive Quantum-DAX is allowed to be.

#[derive(Clone, Debug)]
pub enum RoundaboutProfile {
    Safe,
    Balanced,
    Aggressive,
}

#[derive(Clone, Debug)]
pub struct ConfigProfile {
    pub roundabout_profile: RoundaboutProfile,
    pub enable_qec: bool,
    pub enable_gate_tuning: bool,
    pub enable_aggressive_retry: bool,
}

impl ConfigProfile {
    pub fn safe() -> Self {
        Self {
            roundabout_profile: RoundaboutProfile::Safe,
            enable_qec: true,
            enable_gate_tuning: false,
            enable_aggressive_retry: false,
        }
    }

    pub fn balanced() -> Self {
        Self {
            roundabout_profile: RoundaboutProfile::Balanced,
            enable_qec: true,
            enable_gate_tuning: true,
            enable_aggressive_retry: false,
        }
    }

    pub fn aggressive() -> Self {
        Self {
            roundabout_profile: RoundaboutProfile::Aggressive,
            enable_qec: true,
            enable_gate_tuning: true,
            enable_aggressive_retry: true,
        }
    }

    pub fn roundabout_profile(&self) -> String {
        match self.roundabout_profile {
            RoundaboutProfile::Safe => "safe".to_string(),
            RoundaboutProfile::Balanced => "balanced".to_string(),
            RoundaboutProfile::Aggressive => "aggressive".to_string(),
        }
    }
}
