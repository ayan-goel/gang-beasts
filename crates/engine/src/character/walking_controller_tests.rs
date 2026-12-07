use super::*;

#[test]
fn reset_immediately_clears_reversal_and_recent_direction_history() {
    let mut controller = WalkingController::new(LocomotionConfig::bundled().unwrap());
    let old_velocity = Vector::x() * 3.0;
    controller
        .reversal
        .advance(Vector::x(), old_velocity, 0.2, 60);
    assert_eq!(
        controller
            .reversal
            .advance(-Vector::x(), old_velocity, 0.2, 60),
        1.0
    );
    controller.reset();
    assert_eq!(
        controller
            .reversal
            .advance(-Vector::x(), old_velocity, 0.2, 60),
        0.0
    );
}

#[test]
fn carrying_progress_excludes_platform_motion_stalled_input_and_airborne_travel() {
    let mut walking = WalkingController::new(LocomotionConfig::bundled().unwrap());
    let deck = vector![2., 0., 1.];
    walking.state.support_velocity = deck.into();
    walking.state.feet = [true, false];
    walking.set_input([1., 0.], false).unwrap();
    for (relative, expected) in [
        (Vector::zeros(), 0.),
        (Vector::z() * 2., 0.),
        (-Vector::x(), 0.),
        (Vector::x() * 1.25, 0.5),
        (Vector::x() * 4., 1.),
    ] {
        assert_eq!(
            walking.supported_walk_fraction(deck + relative),
            Some(expected)
        );
    }
    walking.set_input([0.; 2], false).unwrap();
    assert_eq!(
        walking.supported_walk_fraction(deck + Vector::x()),
        Some(0.)
    );
    walking.state.feet = [false; 2];
    assert_eq!(walking.supported_walk_fraction(deck + Vector::x()), None);
}
