use framewell_core::render::adjustment::adjustment_targets;

#[test]
fn adjustment_applies_to_every_lower_track_and_none_above_it() {
    assert_eq!(adjustment_targets(2, 4), 0..2);
    assert!(!adjustment_targets(2, 4).contains(&2));
    assert!(!adjustment_targets(2, 4).contains(&3));
    assert_eq!(adjustment_targets(3, 4), 0..3);
}

#[test]
fn bottom_adjustment_reaches_nothing_and_out_of_range_layers_clamp() {
    assert!(adjustment_targets(0, 4).is_empty());
    assert_eq!(adjustment_targets(9, 4), 0..4);
}
