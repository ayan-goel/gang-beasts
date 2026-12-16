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
            let mut g = fallen(angle, roll);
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
                    "{angle:.2}/{roll:.2} count {count} peak {peak:.2} stance {:?}",
                    g.stance(A)
                ));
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
