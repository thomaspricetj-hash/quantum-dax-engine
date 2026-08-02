//! pts_mapping: Pattern–Tag–Signature mapping.
//!
//! Maps observed temporal patterns to semantic tags and signatures.

use crate::dax_common::delta_packets::DeltaStream;

#[derive(Clone, Debug)]
pub struct PatternTagSignature {
    pub tag: String,
    pub signature: String,
    pub confidence: f64,
}

pub struct PtsMapper;

impl PtsMapper {
    pub fn new() -> Self {
        Self
    }

    /// Build a PTS from a delta stream (placeholder logic).
    pub fn map_stream(&self, stream: &DeltaStream) -> PatternTagSignature {
        let len = stream.len() as f64;
        let confidence = (len / (len + 10.0)).min(1.0);

        PatternTagSignature {
            tag: "generic_pattern".to_string(),
            signature: format!("len={}", stream.len()),
            confidence,
        }
    }
}
