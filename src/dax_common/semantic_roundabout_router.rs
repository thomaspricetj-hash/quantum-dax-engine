// src/dax_common/semantic_roundabout_router.rs

#[derive(Clone, Debug)]
pub struct RoundaboutZone {
    pub id: u32,
    pub label: String,
    pub stability_bias: f64,
}

#[derive(Clone, Debug)]
pub struct RoundaboutRoute {
    pub from_view: crate::dax_common::effective_view::EffectiveViewId,
    pub to_zone: RoundaboutZone,
    pub confidence: f64,
}

pub struct SemanticRoundaboutRouter {
    pub zones: Vec<RoundaboutZone>,
}

impl SemanticRoundaboutRouter {
    pub fn new() -> Self {
        Self {
            zones: vec![
                RoundaboutZone { id: 1, label: "stable_core".into(), stability_bias: 0.9 },
                RoundaboutZone { id: 2, label: "experimental_edge".into(), stability_bias: 0.5 },
                RoundaboutZone { id: 3, label: "high_risk".into(), stability_bias: 0.2 },
            ],
        }
    }

    pub fn route(
        &self,
        view_id: crate::dax_common::effective_view::EffectiveViewId,
        stability_index: f64,
    ) -> RoundaboutRoute {
        let zone = if stability_index > 0.8 {
            &self.zones[0]
        } else if stability_index > 0.5 {
            &self.zones[1]
        } else {
            &self.zones[2]
        };

        RoundaboutRoute {
            from_view: view_id,
            to_zone: zone.clone(),
            confidence: (stability_index * zone.stability_bias).min(1.0),
        }
    }
}
