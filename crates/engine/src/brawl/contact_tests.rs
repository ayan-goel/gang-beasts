use super::tests::{A, duel, run};
use super::*;

fn pair(gap: f32, lateral: f32) -> Duel {
    let mut game = duel();
    let beast = &game.fighters[1].beast;
    for &h in beast.body.parts.iter().chain([&beast.body.ball]) {
        let rb = &mut game.world.bodies[h];
        rb.set_translation(*rb.translation() + vector![lateral, 0., 0.7 - gap], true);
    }
    run(&mut game, 45);
    game
}

#[test]
fn upright_strikes_move_the_opponent_without_tipping_the_attacker() {
    let mut failures = vec![];
    for mode in [None, Some(Hand::Left), Some(Hand::Right)] {
        for (gap, side) in [
            (0.49, 0.),
            (0.62, -0.14),
            (0.75, 0.12),
            (0.84, 0.),
            (1.48, 0.),
        ] {
            let mut g = pair(gap, side);
            let before = g.fighters[1].beast.position(&g.world, BodyPart::Pelvis);
            if let Some(hand) = mode {
                g.set_hand(A, hand, true);
                run(&mut g, 3);
                g.set_hand(A, hand, false);
            } else {
                g.set_headbutt(A, true);
                g.set_headbutt(A, false);
            }
            let mut hits = Vec::new();
            let mut tipped = false;
            for _ in 0..60 {
                g.step();
                tipped |= !g.fighters[0].beast.is_upright();
                for hit in g.hits() {
                    hits.push((hit.tick, hit.region, hit.damage));
                }
            }
            let moved = before.z - g.fighters[1].beast.position(&g.world, BodyPart::Pelvis).z;
            // Require motion beyond idle sway for either hand and at least a head radius for a butt.
            let min = if mode.is_none() { 0.22 } else { 0.08 };
            if tipped
                || if gap > 1. {
                    !hits.is_empty() || g.vitals(super::tests::B).health < 100.
                } else {
                    hits.len() != 1 || moved < min
                }
            {
                failures.push(format!(
                    "{mode:?} at {gap}m: {hits:?} moved {moved:.3}, tipped {tipped}"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn fallen(angle: f32, roll: f32) -> Duel {
    let mut g = pair(2., 0.);
    g.advance_vitals([0., 100., 0., 0., 0., 0., 0., 0.]);
    let body = &g.fighters[1].beast.body;
    // Rotate the whole rig around the pelvis. A fixed gap to the near end
    // prevents a feet-first approach starting with the ankles behind the lifter.
    let pose = Rotation::from_axis_angle(&Vector::y_axis(), angle)
        * Rotation::from_axis_angle(&Vector::x_axis(), std::f32::consts::FRAC_PI_2)
        * Rotation::from_axis_angle(&Vector::y_axis(), roll);
    let pivot = *g.world.bodies[body.parts[2]].translation();
    let extent = if angle.cos() > 0. { 0.65 } else { 0.45 };
    let dest = vector![0., 0.31, -0.16 - extent * angle.cos().abs()];
    for &h in body.parts.iter().chain([&body.ball]) {
        let rb = &mut g.world.bodies[h];
        let point = dest + pose * (*rb.translation() - pivot);
        rb.set_position(
            Isometry::from_parts(point.into(), pose * rb.rotation()),
            true,
        );
        rb.set_linvel(Vector::zeros(), true);
        rb.set_angvel(Vector::zeros(), true);
    }
    run(&mut g, 26);
    g
}

#[test]
fn floor_pickups_work_from_the_head_feet_and_both_flanks() {
    let mut failures = vec![];
    use std::f32::consts::{FRAC_PI_2, PI};
    for angle in [0., FRAC_PI_2, PI, -FRAC_PI_2] {
        for roll in [0., PI] {
            for early_lift in [true, false] {
                let mut g = fallen(angle, roll);
                if early_lift {
                    g.set_lift(A, true);
                }
                for hand in [Hand::Left, Hand::Right] {
                    g.set_hand(A, hand, true);
                }
                let mut count = 0;
                for _ in 0..60 {
                    g.step();
                    count = [Hand::Left, Hand::Right]
                        .into_iter()
                        .filter(|&h| g.grip(A, h).is_some())
                        .count();
                    if count == 2 {
                        break;
                    }
                }
                g.set_lift(A, true);
                let mut peak = 0.0f32;
                for _ in 0..80 {
                    g.step();
                    if g.grip(A, Hand::Left).is_some() || g.grip(A, Hand::Right).is_some() {
                        peak = peak.max(g.fighters[1].beast.center_of_mass(&g.world).y);
                    }
                }
                if count != 2 || peak < 0.78 || !g.fighters[0].beast.is_upright() {
                    failures.push(format!(
                    "{angle:.2}/{roll:.2} early {early_lift} count {count} peak {peak:.2} stance {:?}",
                    g.stance(A)
                ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_running_miss_leaves_the_attacker_on_foot() {
    let mut g = pair(4.8, 0.);
    g.set_input(A, [0., -1.], true).unwrap();
    run(&mut g, 32);
    g.set_headbutt(A, true);
    g.set_headbutt(A, false);
    for i in 0..56 {
        if i == 12 {
            g.set_input(A, [0., 0.], false).unwrap();
        }
        g.step();
        assert!(g.fighters[0].beast.is_upright(), "fell on tick {i}");
        assert!(g.hits().is_empty());
    }
    assert_eq!(g.vitals(A).health, 100.);
}
#[test]
fn jump_and_alternating_real_wall_contacts_allow_a_high_climb() {
    let mut map = crate::MapDefinition::skyline().unwrap();
    map.spawns[0].position = [0., 0., 0.5];
    map.spawns[0].yaw = 0.;
    map.objects[1].center = [0., 1.2, -2.2];
    map.objects[1].half = [2., 1.2, 2.];
    let mut g = Duel::on_map(PhysicsConfig::default(), 2, Some(map), None).unwrap();
    run(&mut g, 60);
    g.set_hand(A, Hand::Left, true);
    g.set_input(A, [0., -1.], false).unwrap();
    for _ in 0..60 {
        g.step();
        if g.grips.wall_anchor(A, Hand::Left).is_some() {
            break;
        }
    }
    assert!(g.grips.wall_anchor(A, Hand::Left).is_some());
    g.set_input(A, [0., 0.], false).unwrap();
    g.set_jump(A, true);
    run(&mut g, 42);
    let hips = |g: &Duel| g.fighters[0].beast.position(&g.world, BodyPart::Pelvis);
    assert!(hips(&g).y < 1.65, "one static hold climbed a wall");
    for hand in [
        Hand::Right,
        Hand::Left,
        Hand::Right,
        Hand::Left,
        Hand::Right,
    ] {
        g.set_hand(A, hand, true);
        run(&mut g, 44);
        if hips(&g).y > 2.4 {
            break;
        }
        let other = if hand == Hand::Right {
            Hand::Left
        } else {
            Hand::Right
        };
        if g.arena_grip(A, hand).is_some() {
            g.set_hand(A, other, false);
        }
    }
    g.set_jump(A, false);
    run(&mut g, 75);
    assert_eq!(g.stance(A), Stance::Standing);
    assert!(
        hips(&g).y > 2.8 && hips(&g).z < -0.35,
        "final hips {:?}",
        hips(&g)
    );
}

#[test]
fn a_second_press_during_windup_charges_one_grounded_strike() {
    let mut g = pair(0.7, 0.);
    g.set_headbutt(A, true);
    g.set_headbutt(A, false);
    run(&mut g, 3);
    g.set_headbutt(A, true);
    let mut hits = Vec::new();
    for _ in 0..62 {
        g.step();
        hits.extend_from_slice(g.hits());
    }
    assert_eq!(hits.len(), 1);
    assert!(hits[0].force_scale > 1.3);
    assert!(g.fighters[0].beast.is_upright());
}

#[test]
fn a_jump_then_headbutt_commits_to_a_head_first_dive() {
    let mut g = pair(3.5, 0.);
    g.set_jump(A, true);
    run(&mut g, 6);
    g.set_headbutt(A, true);
    g.set_headbutt(A, false);
    let mut reach = 0.0f32;
    for _ in 0..32 {
        g.step();
        let b = &g.fighters[0].beast;
        reach = reach.max(
            (b.position(&g.world, BodyPart::Head) - b.position(&g.world, BodyPart::Pelvis))
                .dot(&b.forward()),
        );
    }
    assert!(reach > 0.48, "dive reached {reach}");
    assert!(!g.fighters[0].beast.is_upright());
    assert!(g.hits().is_empty());
}

#[test]
fn a_hold_started_in_recovery_reaches_without_a_spurious_punch() {
    let mut g = pair(3., 0.);
    g.set_headbutt(A, true);
    g.set_headbutt(A, false);
    run(&mut g, 24);
    g.set_hand(A, Hand::Left, true);
    for _ in 0..32 {
        g.step();
        assert_ne!(g.hand_state(A, Hand::Left).phase, HandPhase::Strike);
    }
    assert_eq!(g.hand_state(A, Hand::Left).phase, HandPhase::Reach);
}

#[test]
fn standing_headbutt_loads_the_spine_then_drives_through_in_front() {
    let mut g = pair(2., 0.);
    g.set_headbutt(A, true);
    g.set_headbutt(A, false);
    let mut back = 0.0_f32;
    let mut front = 0.0_f32;
    let mut torso = 0.0_f32;
    for tick in 1..=40 {
        g.step();
        let body = &g.fighters[0].beast;
        let lead = |part| {
            (body.position(&g.world, part) - body.position(&g.world, BodyPart::Pelvis))
                .dot(&body.forward())
        };
        let head = lead(BodyPart::Head);
        if tick <= 11 {
            back = back.min(head);
            torso = torso.min(lead(BodyPart::Chest));
        } else {
            front = front.max(head);
        }
        assert!(body.is_upright());
    }
    // Half a head radius is visible even with the wide group camera.
    assert!(back < -0.14 && torso < -0.04 && front > 0.2);
    assert!(g.fighters[0].beast.position(&g.world, BodyPart::Head).y > 1.1);
}

#[test]
fn a_supported_reach_closes_a_short_gap_and_lifts_from_an_offset() {
    for (gap, side) in [
        (0.6, 0.),
        (0.7, 0.),
        (0.93, 0.),
        (1.07, 0.25),
        (1.1, -0.23),
        (1.9, 0.),
    ] {
        for early in [false, true] {
            let mut game = pair(gap, side);
            game.set_lift(A, early);
            for hand in [Hand::Left, Hand::Right] {
                game.set_hand(A, hand, true);
            }
            run(&mut game, 56);
            let count = [Hand::Left, Hand::Right]
                .into_iter()
                .filter(|h| game.grip(A, *h).is_some())
                .count();
            let before = game.fighters[1]
                .beast
                .position(&game.world, BodyPart::Pelvis)
                .y;
            game.set_lift(A, true);
            run(&mut game, 46);
            let rise = game.fighters[1]
                .beast
                .position(&game.world, BodyPart::Pelvis)
                .y
                - before;

            if gap < 1.2 {
                assert_eq!(count, 2);
                assert!(
                    rise > 0.10 || (early && before > 0.7),
                    "lift from {gap} and offset {side}"
                );
            } else {
                assert_eq!(count, 0);
                assert!(rise.abs() < 0.06);
            }
        }
    }
}
