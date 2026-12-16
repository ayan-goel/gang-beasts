use super::tests::{A, B, duel, run};
use super::*;

fn held_pair() -> Duel {
    let mut game = duel();
    run(&mut game, 60);
    for side in [Hand::Left, Hand::Right] {
        game.set_hand(A, side, true);
    }
    run(&mut game, 48);
    for side in [Hand::Left, Hand::Right] {
        let grip = game
            .grip(A, side)
            .expect("the palm must make contact with the opponent");
        assert_eq!(grip.target, B);
        assert_eq!(game.hand_state(A, side).phase, HandPhase::Gripping);
        assert!(grip.load_n.is_finite());
    }
    game
}

#[test]
fn two_grips_use_independent_joints_and_release_without_a_velocity_jump() {
    let mut game = held_pair();
    assert!(game.stamina(A) < 100.);
    let count = game.world.impulse_joints.len();
    let before = game.fighters[1].beast.velocity(&game.world);
    game.set_hand(A, Hand::Left, false);
    assert!(game.grip(A, Hand::Left).is_none());
    assert!(game.grip(A, Hand::Right).is_some());
    assert_eq!(game.world.impulse_joints.len(), count - 1);
    game.clear_hands(A);
    assert_eq!(game.world.impulse_joints.len(), count - 2);
    assert_eq!(game.fighters[1].beast.velocity(&game.world), before);
    run(&mut game, 120);
    assert_eq!(game.stamina(A), 100.);
}

#[test]
fn knockout_releases_outgoing_grips_and_a_forfeit_detaches_incoming_grips() {
    for owner_down in [false, true] {
        let mut game = held_pair();
        let count = game.world.impulse_joints.len();
        if owner_down {
            game.advance_vitals([100., 0., 0., 0., 0., 0., 0., 0.]);
        } else {
            game.step_with_forfeits(2);
        }
        assert_eq!(game.world.impulse_joints.len(), count - 2);
        assert!(game.grip(A, Hand::Left).is_none());
        assert!(game.grip(A, Hand::Right).is_none());
    }
}

#[test]
fn a_supported_two_hand_lift_can_carry_then_release_a_limp_opponent() {
    let mut game = held_pair();
    game.advance_vitals([0., 100., 0., 0., 0., 0., 0., 0.]);
    game.set_lift(A, true);
    let mut peak = 0.0f32;
    for _ in 0..90 {
        game.step();
        let height = game.fighters[1]
            .beast
            .position(&game.world, BodyPart::Pelvis)
            .y;
        peak = peak.max(height);
        if height > 0.78
            && game.grip(A, Hand::Left).is_some()
            && game.grip(A, Hand::Right).is_some()
        {
            game.set_input(A, [0., -1.], true).unwrap();
            run(&mut game, 36);
            let speed = game.fighters[1].beast.velocity(&game.world);
            assert!(game.grip(A, Hand::Left).is_some() || game.grip(A, Hand::Right).is_some());
            game.clear_hands(A);
            assert_eq!(game.fighters[1].beast.velocity(&game.world), speed);
            assert!(speed.z < -0.2, "no momentum on release: {speed}");
            return;
        }
    }
    panic!("pelvis only reached {peak} m");
}
