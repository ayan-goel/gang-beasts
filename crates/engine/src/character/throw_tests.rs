use super::punch_drive_tests::facing;
use super::*;
use crate::{BodyPart, Hand};

fn pelvis(d: &Duel, id: FighterId) -> Vector<Real> {
    *d.world.bodies[d.fighters[id as usize].bodies[BodyPart::Pelvis.index()]].translation()
}

/// Walk up to a knocked-out opponent, grab it with both hands and start lifting.
pub(super) fn lifted_victim() -> Duel {
    let mut d = facing(0.5, 0.);
    let (a, b) = (FighterId::First, FighterId::Second);
    d.vitals[b as usize].advance(d.tick, 1000., &d.health_rules);
    for _ in 0..40 {
        d.step();
    }
    for hand in [Hand::Left, Hand::Right] {
        d.set_hand(a, hand, true);
    }
    for _ in 0..240 {
        // Walk up to the limp body, then stand over it while reaching down.
        let me = pelvis(&d, a);
        let them = pelvis(&d, b);
        let (x, z) = (them.x - me.x, them.z - me.z);
        let gap = x.hypot(z);
        let walk = if gap > 0.6 {
            [x / gap, z / gap]
        } else {
            [0., 0.]
        };
        d.set_input(a, walk, false).unwrap();
        d.step();
        if [Hand::Left, Hand::Right]
            .iter()
            .all(|&h| d.grip(a, h).is_some())
        {
            break;
        }
    }
    d.set_input(a, [0., 0.], false).unwrap();
    assert!(
        [Hand::Left, Hand::Right]
            .iter()
            .all(|&h| d.grip(a, h).is_some()),
        "both hands should hold the limp opponent"
    );
    d.set_lift(a, true);
    d
}

/// Lift until the body is overhead, then let go (with or without the lift still held) and
/// report the lift height reached and the horizontal travel after release.
fn lift_and_release(keep_lifting: bool) -> (f32, f32, f32) {
    let mut d = lifted_victim();
    let (a, b) = (FighterId::First, FighterId::Second);
    let mut raised = f32::NEG_INFINITY;
    // Release as a player would: once the body is held well off the floor, or after 2.5 s.
    for _ in 0..150 {
        d.step();
        raised = raised.max(pelvis(&d, b).y - pelvis(&d, a).y);
        if pelvis(&d, b).y - pelvis(&d, a).y > 0.25 {
            break;
        }
        // The lifter must carry the weight without toppling. The chest starts the
        // lift bent over the body, so judge the hips.
        let hips =
            d.world.bodies[d.fighters[0].bodies[BodyPart::Pelvis.index()]].rotation() * Vector::y();
        assert!(hips.y > 0.5, "lifter toppled under the load");
    }
    d.set_lift(a, keep_lifting);
    let before = pelvis(&d, b);
    for hand in [Hand::Left, Hand::Right] {
        d.set_hand(a, hand, false);
    }
    let tumble = d.poise[b as usize].tumble;
    for _ in 0..60 {
        d.step();
    }
    let moved = pelvis(&d, b) - before;
    (raised, moved.x.hypot(moved.z), f32::from(tumble))
}

#[test]
fn a_knocked_out_fighter_can_be_picked_up_and_thrown() {
    let (raised, thrown, tumble) = lift_and_release(true);
    // Lifted from the floor to above the lifter's hips: before stooping, hands
    // never got below about 0.6 m and a limp body could not be held at all.
    assert!(raised > 0.25, "only raised {raised}");
    assert!(thrown > 2., "throw travelled {thrown}");
    assert!(tumble > 0.);
    let (_, dropped, no_tumble) = lift_and_release(false);
    assert!(dropped < 1.2, "a plain release travelled {dropped}");
    assert_eq!(no_tumble, 0.);
}

#[test]
fn an_overhead_throw_follows_the_releasing_hand_relative_to_its_support() {
    let owner = FighterId::First;
    let target = FighterId::Second;
    for (side, deck_speed) in [(-1., 0.), (1., 0.), (-1., 5.), (0., 5.)] {
        let mut game = lifted_victim();
        for _ in 0..150 {
            game.step();
            if pelvis(&game, target).y - pelvis(&game, owner).y > 0.25 {
                break;
            }
        }
        assert!(pelvis(&game, target).y - pelvis(&game, owner).y > 0.25);
        let chest = game.fighters[0].bodies[BodyPart::Chest.index()];
        let heading = game.world.bodies[chest].rotation() * -Vector::z();
        let forward = vector![heading.x, 0., heading.z].normalize();
        let right = forward.cross(&Vector::y());
        game.set_input(owner, [right.x, right.z], true).unwrap();
        let carriage = right * deck_speed;
        game.fighters[0].walking.state.support_velocity = carriage.into();
        let hand = game.fighters[0].bodies[Hand::Right.body().index()];
        game.world.bodies[hand].set_linvel(carriage + right * (4. * side), true);
        game.world.bodies[hand].set_angvel(Vector::zeros(), true);
        let hip = game.fighters[1].bodies[BodyPart::Pelvis.index()];
        let before = *game.world.bodies[hip].linvel();
        game.set_hand(owner, Hand::Left, false);
        assert_eq!(*game.world.bodies[hip].linvel(), before);
        game.set_hand(owner, Hand::Right, false);
        let bonus = game.world.bodies[hip].linvel() - before;
        let intended = if side == 0. { forward } else { right * side };
        assert!(
            (bonus.dot(&intended) - game.combat.throw.forward_speed_m_s).abs() < 0.001,
            "{side}, {deck_speed}: {bonus:?}"
        );
        assert!((bonus.y - game.combat.throw.upward_speed_m_s).abs() < 0.001);
    }
}

#[test]
fn power_throw_can_land_a_physical_followup_headbutt() {
    let (owner, target) = (FighterId::First, FighterId::Second);
    for follow_up in [false, true] {
        let mut game = super::lift_tests::encounter();
        let start = pelvis(&game, target);
        game.set_lift(owner, true);
        for _ in 0..14 {
            game.step();
        }
        assert!(pelvis(&game, target).y > start.y + 0.075);
        assert!(
            [Hand::Left, Hand::Right]
                .into_iter()
                .all(|h| game.grip(owner, h).is_some())
        );
        for hand in [Hand::Left, Hand::Right] {
            game.set_hand(owner, hand, false);
        }
        if follow_up {
            game.set_headbutt(owner, true);
            game.set_headbutt(owner, false);
        }
        let mut hit = false;
        for _ in 0..24 {
            game.step();
            hit |= game.hits().iter().any(|h| {
                h.attacker == owner
                    && h.defender == target
                    && h.source == crate::StrikeSource::Headbutt
                    && h.damage > 0.
            });
        }
        assert_eq!(hit, follow_up);
    }
}

#[test]
fn crouching_tiger_retracts_the_head_and_allows_an_upward_punch() {
    let owner = FighterId::First;
    let mut game = facing(3., 0.);
    let head = game.fighters[0].bodies[BodyPart::Head.index()];
    let hip = game.fighters[0].bodies[BodyPart::Pelvis.index()];
    let initial = game.world.bodies[head].translation() - game.world.bodies[hip].translation();
    game.set_jump(owner, true);
    game.set_headbutt(owner, true);
    game.set_kick(owner, true);
    for _ in 0..24 {
        game.step();
    }
    let crouch = game.world.bodies[head].translation() - game.world.bodies[hip].translation();
    assert!(game.fighters[0].walking.crouching_tiger);
    assert!(crouch.z > initial.z + 0.04, "{initial:?} -> {crouch:?}");
    let fist = game.fighters[0].bodies[Hand::Left.body().index()];
    let start = game.world.bodies[fist].translation().y;
    game.set_hand(owner, Hand::Left, true);
    game.set_hand(owner, Hand::Left, false);
    let mut rise = 0.0_f32;
    for _ in 0..18 {
        game.step();
        rise = rise.max(game.world.bodies[fist].translation().y - start);
    }
    assert!(rise > 0.08, "rise {rise}");
    game.clear_kick(owner);
    game.step();
    assert!(!game.fighters[0].walking.crouching_tiger);
}

#[test]
fn a_jump_delays_new_grips_and_keeps_existing_joints() {
    let owner = FighterId::First;
    let mut game = super::lift_tests::encounter();
    let grip = game.grip(owner, Hand::Left).unwrap();
    game.set_jump(owner, true);
    game.step();
    assert_eq!(game.fighters[0].walking.grab_delay_ticks, 3);
    assert_eq!(
        game.grip(owner, Hand::Left).unwrap().created_tick,
        grip.created_tick
    );
    for delay in [2, 1, 0] {
        game.step();
        assert_eq!(game.fighters[0].walking.grab_delay_ticks, delay);
    }
}

#[test]
fn lowering_a_held_fighter_slams_only_on_a_surface_impact() {
    let (owner, target) = (FighterId::First, FighterId::Second);
    for release in [false, true] {
        let mut game = lifted_victim();
        for _ in 0..150 {
            game.step();
            if pelvis(&game, target).y > pelvis(&game, owner).y + 0.25 {
                break;
            }
        }
        assert!(pelvis(&game, target).y > pelvis(&game, owner).y + 0.25);
        // Restore the test victim after the lift so contact damage is observable.
        game.vitals[1] = crate::Vitals::new(&game.health_rules);
        let initial = game.vitals(target).health;
        game.set_lift(owner, false);
        if release {
            game.clear_hands(owner);
        }
        assert_eq!(game.vitals(target).health, initial);
        let mut low = initial;
        for _ in 0..65 {
            game.step();
            low = low.min(game.vitals(target).health);
        }
        assert_eq!(low < initial, !release, "released={release}, health {low}");
    }
}

#[test]
fn a_hard_swing_breaks_a_grab_back_but_a_slow_swing_does_not() {
    let (owner, target) = (FighterId::First, FighterId::Second);
    for fast in [false, true] {
        let mut game = facing(0.65, 0.);
        for id in [owner, target] {
            game.set_hand(id, Hand::Right, true);
            game.set_input(id, [0., if id == owner { -1. } else { 1. }], false)
                .unwrap();
        }
        for _ in 0..120 {
            game.step();
            if [owner, target]
                .into_iter()
                .all(|id| game.grip(id, Hand::Right).is_some())
            {
                break;
            }
        }
        assert!(
            [owner, target]
                .into_iter()
                .all(|id| game.grip(id, Hand::Right).is_some()),
            "mutual grips {:?} {:?}",
            game.grip(owner, Hand::Right),
            game.grip(target, Hand::Right)
        );
        // Hold lift height constant and vary only the palm's measured swing speed.
        for handle in game.fighters[1].bodies {
            let b = &mut game.world.bodies[handle];
            b.set_translation(b.translation() + Vector::y() * 0.8, true);
        }
        game.set_lift(owner, true);
        game.set_input(owner, [1., 0.], true).unwrap();
        game.set_hand(owner, Hand::Left, false);
        let palm = game.fighters[0].bodies[Hand::Right.body().index()];
        game.world.bodies[palm].set_angvel(Vector::zeros(), true);
        game.world.bodies[palm].set_linvel(Vector::x() * if fast { 6. } else { 3. }, true);
        game.set_hand(owner, Hand::Right, false);
        assert_eq!(game.grip(target, Hand::Right).is_none(), fast);
    }
}

#[test]
fn sunset_flip_from_two_high_grips() {
    let owner = FighterId::First;
    let mut game = facing(0.55, 0.35);
    game.set_lift(owner, true);
    for _ in 0..28 {
        game.step();
    }
    for h in [Hand::Left, Hand::Right] {
        game.set_hand(owner, h, true);
    }
    game.set_input(owner, [0., -1.], false).unwrap();
    for _ in 0..75 {
        game.step();
        if [Hand::Left, Hand::Right].into_iter().all(|h| {
            game.grip(owner, h)
                .is_some_and(|g| matches!(g.region, BodyPart::Head | BodyPart::Chest))
        }) {
            break;
        }
    }
    game.set_headbutt(owner, true);
    let mut above = -10.0_f32;
    for _ in 0..50 {
        game.step();
        let handles = game.fighters[0].bodies;
        let height = |p: BodyPart| game.world.bodies[handles[p.index()]].translation().y;
        let feet = height(BodyPart::LeftFoot).min(height(BodyPart::RightFoot));
        let palms = height(BodyPart::LeftHand).max(height(BodyPart::RightHand));
        above = above.max(feet - palms);
    }
    assert!(above > 0.25, "feet above handholds by {above}");
    let across = pelvis(&game, FighterId::Second) - pelvis(&game, owner);
    game.set_input(owner, [across.x, across.z], false).unwrap();
    game.set_headbutt(owner, false);
    let mut max_diff = -10.0_f32;
    let mut can_throw = false;
    for _ in 0..75 {
        game.step();
        max_diff = max_diff.max(pelvis(&game, FighterId::Second).y - pelvis(&game, owner).y);
        if pelvis(&game, FighterId::Second).y - pelvis(&game, owner).y > 0.18
            && [Hand::Left, Hand::Right]
                .into_iter()
                .any(|h| game.grip(owner, h).is_some())
        {
            game.set_hand(owner, Hand::Left, false);
            game.set_hand(owner, Hand::Right, false);
            can_throw = !game.lifting[0];
            break;
        }
    }
    assert!(
        can_throw,
        "opponent stayed out of throwing position: {max_diff}"
    );
}

#[test]
fn a_thrown_fighter_takes_wall_impact_damage_only_once() {
    let (owner, target) = (FighterId::First, FighterId::Second);
    for thrown in [false, true] {
        let mut game = lifted_victim();
        for _ in 0..150 {
            game.step();
            if pelvis(&game, target).y > pelvis(&game, owner).y + 0.25 {
                break;
            }
        }
        if !thrown {
            game.set_lift(owner, false);
        }
        for h in [Hand::Left, Hand::Right] {
            game.set_hand(owner, h, false);
        }
        game.vitals[1] = crate::Vitals::new(&game.health_rules);
        let start = pelvis(&game, target);
        game.world
            .colliders
            .insert(ColliderBuilder::cuboid(0.1, 4., 4.).translation(vector![
                start.x + 0.95,
                2.,
                start.z
            ]));
        // Both trials have identical incoming motion against the same hard surface.
        for h in game.fighters[1].bodies {
            game.world.bodies[h].set_linvel(Vector::x() * 6., true);
        }
        let mut losses = 0;
        let mut last = game.vitals(target).health;
        for _ in 0..30 {
            game.step();
            let health = game.vitals(target).health;
            if health < last {
                losses += 1;
            }
            last = health;
        }
        assert_eq!(losses, usize::from(thrown));
    }
}
