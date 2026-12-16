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

fn catch_rim() -> Duel {
    let mut arena = crate::MapDefinition::skyline().unwrap();
    // Start just beyond the south edge. Gravity must bring the palms to the
    // lip through ordinary simulation, without a pre-installed constraint.
    arena.spawns[0].position = [0., 0., 10.42];
    arena.spawns[0].yaw = 0.;
    let mut game = Duel::on_map(PhysicsConfig::default(), 2, Some(arena), None).unwrap();
    for hand in [Hand::Left, Hand::Right] {
        game.set_hand(A, hand, true);
    }
    run(&mut game, 90);
    assert!(
        [Hand::Left, Hand::Right]
            .iter()
            .any(|&side| game.arena_grip(A, side) == Some(1)),
        "missed the rim, hips {:?}",
        game.fighters[0]
            .beast
            .position(&game.world, BodyPart::Pelvis)
    );
    game
}

#[test]
fn hanging_drains_stamina_and_release_allows_a_fall() {
    let mut game = catch_rim();
    let before = game.stamina(A);
    run(&mut game, 90);
    assert!(game.stamina(A) < before);
    let hips = game.fighters[0]
        .beast
        .position(&game.world, BodyPart::Pelvis);
    assert!(hips.y < 0. && hips.y > -2., "hanging at {hips:?}");
    game.clear_hands(A);
    run(&mut game, 90);
    assert!(
        game.fighters[0]
            .beast
            .position(&game.world, BodyPart::Pelvis)
            .y
            < -6.
    );
}

#[test]
fn holding_jump_from_a_clear_lip_restores_footing() {
    let mut game = catch_rim();
    game.set_jump(A, true);
    run(&mut game, 165);
    let hips = game.fighters[0]
        .beast
        .position(&game.world, BodyPart::Pelvis);
    assert!(hips.y > 0.45 && hips.z < 9.8, "pull-up ended at {hips:?}");
    assert_eq!(game.stance(A), Stance::Standing);
    for hand in [Hand::Left, Hand::Right] {
        assert!(game.arena_grip(A, hand).is_none());
    }
}

#[test]
fn an_occupied_landing_keeps_the_climber_on_the_rim() {
    let mut game = catch_rim();
    game.world.colliders.insert(
        ColliderBuilder::cuboid(1., 0.55, 0.4)
            .translation(vector![0., 0.55, 9.5])
            .collision_groups(crate::arena::stage_groups()),
    );
    game.set_jump(A, true);
    run(&mut game, 100);
    assert!(
        game.fighters[0]
            .beast
            .position(&game.world, BodyPart::Pelvis)
            .y
            < 0.
    );
    assert!(
        [Hand::Left, Hand::Right]
            .into_iter()
            .any(|h| game.arena_grip(A, h).is_some())
    );
}

#[test]
fn a_grabbed_opponent_can_be_headbutted_at_close_range() {
    let mut game = held_pair();
    game.set_headbutt(A, true);
    game.set_headbutt(A, false);
    let mut landed = Vec::new();
    for _ in 0..45 {
        game.step();
        landed.extend_from_slice(game.hits());
    }
    assert_eq!(landed.len(), 1, "{landed:?}");
    assert_eq!(landed[0].source, StrikeSource::Headbutt);
    assert_eq!(landed[0].defender, B);
    assert!(game.fighters[0].beast.is_upright());
}

#[test]
fn a_two_hand_lift_raises_a_standing_opponent_after_a_diagonal_approach() {
    let mut g = Duel::skyline_match(PhysicsConfig::default()).unwrap();
    run(&mut g, 210);
    // Project the keyboard axes through the opening camera, then round
    // once at the simulation boundary, as the WASM client does.
    let camera = |[x, z]: [f64; 2]| {
        let len = x.hypot(z).max(1.) * 1f64.hypot(0.18);
        [((x + 0.18 * z) / len) as f32, ((z - 0.18 * x) / len) as f32]
    };
    for (a, b, ticks, stop) in [
        ([1., -1.], [-1., 1.], 47, 21),
        ([1., 0.], [-1., 0.], 14, 22),
        ([1., -1.], [0., 0.], 16, 15),
    ] {
        g.set_input(A, camera(a), false).unwrap();
        g.set_input(B, camera(b), false).unwrap();
        run(&mut g, ticks);
        g.set_input(A, [0., 0.], false).unwrap();
        g.set_input(B, [0., 0.], false).unwrap();
        run(&mut g, stop);
    }
    for hand in [Hand::Left, Hand::Right] {
        g.set_hand(A, hand, true);
    }
    run(&mut g, 50);
    let hip = |g: &Duel| g.fighters[1].beast.position(&g.world, BodyPart::Pelvis).y;
    let start = hip(&g);
    for hand in [Hand::Left, Hand::Right] {
        assert!(g.grip(A, hand).is_some());
    }
    g.set_lift(A, true);
    run(&mut g, 45);
    assert!(g.fighters[0].beast.is_upright());
    assert!(hip(&g) > start + 0.1, "{start} -> {}", hip(&g));
}

#[test]
fn release_launches_a_lifted_rival_but_cancelling_never_throws() {
    let mut g = held_pair();
    g.set_lift(A, true);
    run(&mut g, 45);
    assert!(g.grip(A, Hand::Left).is_some() && g.grip(A, Hand::Right).is_some());
    let start = g.fighters[1].beast.center_of_mass(&g.world);
    g.set_hand(A, Hand::Left, false);
    let shared = g.fighters[1].beast.velocity(&g.world);
    g.set_hand(A, Hand::Right, false);
    let out = g.fighters[1].beast.velocity(&g.world);
    run(&mut g, 40);
    let end = g.fighters[1].beast.center_of_mass(&g.world);
    assert!(shared.z.abs() < 2., "first hand released too early");
    assert!(out.z < -4.5 && out.y > 2. && end.z < start.z - 2.7);
    let mut cancelled = held_pair();
    cancelled.set_lift(A, true);
    run(&mut cancelled, 45);
    let before = cancelled.fighters[1].beast.velocity(&cancelled.world);
    cancelled.clear_hands(A);
    assert_eq!(
        before,
        cancelled.fighters[1].beast.velocity(&cancelled.world)
    );
}

#[test]
fn releasing_lift_once_transfers_the_run_up_into_a_longer_throw() {
    let mut speeds = Vec::new();
    for running in [false, true] {
        let mut g = held_pair();
        g.set_lift(A, true);
        run(&mut g, 24);
        if running {
            g.set_input(A, [0., -1.], true).unwrap();
        }
        run(&mut g, 21);
        g.set_lift(A, false);
        assert!(g.grip(A, Hand::Left).is_none() && g.grip(A, Hand::Right).is_none());
        let out = g.fighters[1].beast.velocity(&g.world);
        speeds.push(-out.z);
        for hand in [Hand::Left, Hand::Right] {
            g.set_hand(A, hand, false);
        }
        assert_eq!(g.fighters[1].beast.velocity(&g.world), out);
    }
    assert!(speeds[1] > speeds[0] + 0.4, "{speeds:?}");
}
