use quantum_dax_engine::dax_common::semantic_roundabout_router::SemanticRoundaboutRouter;
use quantum_dax_engine::dax_common::effective_view::EffectiveViewId;

#[test]
fn test_roundabout_routing() {
    let router = SemanticRoundaboutRouter::new();

    let route = router.route(EffectiveViewId(1), 0.9);
    assert_eq!(route.to_zone.label, "stable_core");

    let route2 = router.route(EffectiveViewId(2), 0.4);
    assert_eq!(route2.to_zone.label, "high_risk");
}
