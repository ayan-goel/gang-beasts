use super::{Duel, FighterId, ledge_tests::falling_reach};
use crate::{BodyPart, Hand};

pub(super) const CORAL: FighterId = FighterId::First;

pub(super) fn hanging() -> Duel {
    let mut game = falling_reach(&[Hand::Left, Hand::Right], 0.53);
    for _ in 0..195 {
        game.step();
    }
    assert_eq!(game.arena_grip(CORAL, Hand::Left), Some(1));
    assert_eq!(game.arena_grip(CORAL, Hand::Right), None);
    game
}

fn hips(game: &Duel) -> [f32; 3] {
    game.body_states(CORAL)[BodyPart::Pelvis.index()]
        .state
        .position
}

#[test]
fn one_hand_pull_returns_a_hanging_fighter_to_supported_play() {
    let mut game = hanging();
    let mut previous = hips(&game);
    assert!(previous[1] < -0.5);
    game.set_jump(CORAL, true);
    for tick in 0..300 {
        game.step();
        let now = hips(&game);
        let displacement =
            rapier3d::prelude::Vector::from(now) - rapier3d::prelude::Vector::from(previous);
        assert!(displacement.norm() < 0.24, "unphysical step at {tick}");
        previous = now;
    }
    assert!(
        previous[1] > 0.55 && previous[2] > -10.0,
        "pelvis after pulling {previous:?}"
    );
    for h in [Hand::Left, Hand::Right] {
        assert_eq!(game.arena_grip(CORAL, h), None);
    }
    assert!(game.fighters[0].walking.state.feet.contains(&true));
    game.clear_jump(CORAL);
    game.clear_hands(CORAL);
    game.set_input(CORAL, [0., 1.], false).unwrap();
    for _ in 0..90 {
        game.step();
    }
    assert!(hips(&game)[2] > previous[2] + 1.);
}

#[test]
fn pulling_from_two_hands_finishes_on_the_roof() {
    let mut game =
        super::ledge_tests::falling_at(&[Hand::Left, Hand::Right], 0.57, std::f32::consts::PI);
    for _ in 0..100 {
        game.step();
    }
    for h in [Hand::Left, Hand::Right] {
        assert_eq!(game.arena_grip(CORAL, h), Some(1), "{h:?}");
    }
    game.set_jump(CORAL, true);
    for _ in 0..360 {
        game.step();
    }
    let p = game.body_states(CORAL)[BodyPart::Pelvis.index()]
        .state
        .position;
    assert!(p[1] > 0.55 && p[2] > -10., "two-hand pelvis {p:?}");
    assert!(game.fighters[0].walking.state.feet.contains(&true));
}

#[test]
fn the_real_west_walkway_catch_can_be_mantled() {
    use crate::PhysicsConfig;
    let mut game = Duel::skyline(PhysicsConfig::default()).unwrap();
    for tick in 0..7720 {
        match tick {
            6800 => game.set_input(CORAL, [-1., 0.], false).unwrap(),
            7050 => game.set_input(CORAL, [1., 0.], false).unwrap(),
            7078 => game.set_input(CORAL, [0., 0.], false).unwrap(),
            7160 => {
                for h in [Hand::Left, Hand::Right] {
                    game.set_hand(CORAL, h, true);
                }
            }
            7320 => {
                assert_eq!(game.arena_grip(CORAL, Hand::Right), Some(1));
                game.set_jump(CORAL, true);
            }
            _ => {}
        }
        game.step();
    }
    let p = game.body_states(CORAL)[BodyPart::Pelvis.index()]
        .state
        .position;
    assert!(p[0] > -10. && p[1] > 0.55, "west rescue pelvis {p:?}");
    assert!(game.fighters[0].walking.state.feet.contains(&true));
}

#[test]
fn nearby_catches_allow_the_fall_to_settle_before_the_player_pulls_up() {
    // A few input ticks change the landing angle on the same walkway. Each run
    // must make real palm contact, bear the hanging load and return to foot support.
    // Upright assist keeps a fighter from tipping toward the lip as the floor
    // drops, so the latest stop (about 4 cm further back) now falls clear.
    for stop in 7076..=7082 {
        let mut game = Duel::skyline(crate::PhysicsConfig::default()).unwrap();
        let mut caught = None;
        for tick in 0..7750 {
            match tick {
                6800 => game.set_input(CORAL, [-1., 0.], false).unwrap(),
                7050 => game.set_input(CORAL, [1., 0.], false).unwrap(),
                t if t == stop => game.set_input(CORAL, [0., 0.], false).unwrap(),
                7160 => {
                    for hand in [Hand::Left, Hand::Right] {
                        game.set_hand(CORAL, hand, true);
                    }
                }
                _ => {}
            }
            let held = [Hand::Left, Hand::Right]
                .iter()
                .any(|&hand| game.arena_grip(CORAL, hand) == Some(1));
            if tick >= 7200 && held && caught.is_none() {
                caught = Some(tick);
            }
            if caught.is_some_and(|start| tick == start + 40) {
                let hip = hips(&game);
                assert!(
                    held && hip[0] < -10. && hip[1] < -0.4,
                    "stop {stop}: lost catch at {hip:?}"
                );
                game.set_jump(CORAL, true);
            }
            game.step();
        }
        assert!(caught.is_some(), "stop {stop}: missed lip");
        let hip = hips(&game);
        assert!(
            hip[0] > -10. && hip[1] > 0.55 && game.fighters[0].walking.state.feet.contains(&true),
            "stop {stop}: failed to recover at {hip:?}"
        );
    }
}

#[test]
fn opposite_steering_moves_the_hips_along_the_lip_during_a_one_hand_pull() {
    let mut positions = Vec::new();
    for side in [-1., 1.] {
        let mut game = hanging();
        game.set_input(CORAL, [side, 0.], false).unwrap();
        game.set_jump(CORAL, true);
        for _ in 0..24 {
            game.step();
        }
        assert_eq!(game.arena_grip(CORAL, Hand::Left), Some(1));
        positions.push(hips(&game)[0]);
        game.set_input(CORAL, [0., 0.], false).unwrap();
        for _ in 0..300 {
            game.step();
        }
        assert!(game.fighters[0].walking.state.feet.contains(&true));
        assert!(hips(&game)[2] > -10.);
    }
    assert!(
        positions[1] - positions[0] > 0.1,
        "hip positions {positions:?}"
    );
}

#[test]
fn handstand_swings_both_feet_over_the_lip_until_the_player_lets_go() {
    let mut both =
        super::ledge_tests::falling_at(&[Hand::Left, Hand::Right], 0.57, std::f32::consts::PI);
    for _ in 0..100 {
        both.step();
    }
    assert_eq!(both.arena_grip(CORAL, Hand::Right), Some(1));
    for mut g in [hanging(), both] {
        g.set_headbutt(CORAL, true);
        for _ in 0..3 {
            g.step();
        }
        g.set_jump(CORAL, true);
        let mut ready = 0;
        for _ in 0..200 {
            g.step();
            let poses = g.body_states(CORAL);
            let head = poses[BodyPart::Head.index()].state.position;
            let over = [BodyPart::LeftFoot, BodyPart::RightFoot]
                .iter()
                .all(|part| {
                    let foot = poses[part.index()].state.position;
                    foot[1] > head[1] + 0.12 && foot[2] > -9.65
                });
            assert!(
                [Hand::Left, Hand::Right]
                    .iter()
                    .any(|&h| g.arena_grip(CORAL, h) == Some(1))
            );
            ready = if over { ready + 1 } else { 0 };
            if ready >= 5 {
                break;
            }
        }
        assert!(ready >= 5, "legs never crossed above the head");
        for h in [Hand::Left, Hand::Right] {
            g.set_hand(CORAL, h, false);
        }
        g.set_jump(CORAL, false);
        g.set_headbutt(CORAL, false);
        for _ in 0..180 {
            g.step();
        }
        assert!(hips(&g)[1] > 0.55 && hips(&g)[2] > -10.);
        assert!(g.fighters[0].walking.state.feet.contains(&true));
    }
}

#[test]
fn pressing_headbutt_after_jump_keeps_the_ordinary_pull() {
    let mut g = hanging();
    g.set_jump(CORAL, true);
    g.set_headbutt(CORAL, true);
    g.step();
    assert!(!g.pulls[0].handstand);
}

fn wall_encounter() -> Duel {
    let mut map = crate::MapDefinition::skyline().unwrap();
    map.spawns[0].position = [0., 0., 0.5];
    map.spawns[0].yaw = 0.;
    map.objects[1].center = [0., 1.4, -2.2];
    map.objects[1].half = [2., 1.4, 2.0];
    let mut g = Duel::on_map(crate::PhysicsConfig::default(), 2, Some(map), None).unwrap();
    for _ in 0..60 {
        g.step();
    }
    g.set_hand(CORAL, Hand::Left, true);
    g.set_input(CORAL, [0., -1.], false).unwrap();
    for _ in 0..150 {
        g.step();
        if g.grips.wall_anchor(CORAL, Hand::Left).is_some() {
            break;
        }
    }
    assert!(g.grips.wall_anchor(CORAL, Hand::Left).is_some());
    g.set_input(CORAL, [0., 0.], false).unwrap();
    g.set_jump(CORAL, true);
    g
}

#[test]
fn holding_one_wall_contact_cannot_climb_indefinitely_and_releasing_it_drops_the_fighter() {
    let mut g = wall_encounter();
    let grip = g.grips.wall_anchor(CORAL, Hand::Left).unwrap();
    let height = (g.world.bodies[grip.1].position() * grip.2).y;
    let mut braced_ticks = 0;
    let wall = g.world.bodies[grip.1].colliders()[0];
    for _ in 0..90 {
        g.step();
        if [BodyPart::LeftFoot, BodyPart::RightFoot]
            .iter()
            .any(|part| {
                let sole = g.world.bodies[g.fighters[0].bodies[part.index()]].colliders()[0];
                g.world
                    .narrow_phase
                    .contact_pair(sole, wall)
                    .is_some_and(|pair| {
                        pair.has_any_active_contact && pair.total_impulse_magnitude() > 0.01
                    })
            })
        {
            braced_ticks += 1;
        }
        assert!(hips(&g)[1] < height + 0.3);
        assert_eq!(g.grips.wall_anchor(CORAL, Hand::Left), Some(grip));
    }
    assert!(
        braced_ticks >= 3,
        "loaded sole-to-wall contacts on {braced_ticks} ticks"
    );
    g.set_hand(CORAL, Hand::Left, false);
    for _ in 0..90 {
        g.step();
    }
    assert!(hips(&g)[1] < 1.);
    assert_eq!(g.arena_grip(CORAL, Hand::Left), None);
}

#[test]
fn a_fighter_climbs_a_tall_wall_by_alternating_physical_handholds() {
    let mut g = wall_encounter();
    let anchor = |g: &Duel, h: Hand| {
        g.grips
            .wall_anchor(CORAL, h)
            .map(|(_, body, p)| (g.world.bodies[body].position() * p).y)
    };
    let mut high = anchor(&g, Hand::Left).unwrap();
    let mut holding = Hand::Left;
    let mut gained = 0;
    for _ in 0..6 {
        for _ in 0..10 {
            g.step();
        }
        let next = if holding == Hand::Left {
            Hand::Right
        } else {
            Hand::Left
        };
        g.set_hand(CORAL, next, true);
        let mut reached = None;
        for _ in 0..80 {
            g.step();
            if let Some(y) = anchor(&g, next) {
                reached = Some(y);
                break;
            }
        }
        let y = reached.unwrap_or_else(|| {
            panic!(
                "next hand {next:?} missed from {high}, hips {:?}, stamina {}, grips {:?}, {:?}",
                hips(&g),
                g.stamina(CORAL),
                g.arena_grip(CORAL, holding),
                g.arena_grip(CORAL, next)
            )
        });
        assert!(y > high + 0.10, "{high} to {y}");
        gained += 1;
        high = y;
        g.set_hand(CORAL, holding, false);
        holding = next;
        if y > 2.70 {
            break;
        }
    }
    assert!(gained >= 2 && high > 2.70, "highest hand {high}");
    for _ in 0..300 {
        g.step();
    }
    assert!(hips(&g)[1] > 3.25, "hips after crest {:?}", hips(&g));
    assert!(g.fighters[0].walking.state.feet.contains(&true));
}

#[test]
fn successive_ledge_springs_lose_height_until_the_feet_land() {
    let spring_peak = |g: &mut Duel| {
        let y = hips(g)[1];
        g.set_jump(CORAL, true);
        g.set_jump(CORAL, false);
        g.step();
        g.set_jump(CORAL, true);
        g.set_jump(CORAL, false);
        let mut peak = 0f32;
        for _ in 0..20 {
            g.step();
            peak = peak.max(hips(g)[1] - y);
        }
        peak
    };
    let mut first = hanging();
    let full = spring_peak(&mut first);
    // Start each measurement at the same physical hang so residual swing cannot
    // be mistaken for stronger assistance. Carry only the fatigue from real taps.
    let mut second = hanging();
    second.springs[0] = first.springs[0];
    second.clear_jump(CORAL);
    let tired = spring_peak(&mut second);
    assert!(
        full > 0.06 && tired < full - 0.01,
        "spring heights {full} then {tired}"
    );
    second.set_jump(CORAL, true);
    for _ in 0..300 {
        second.step();
    }
    assert!(second.fighters[0].has_stage_footing(&second.world));
    let mut rested = hanging();
    rested.springs[0] = second.springs[0];
    assert!((spring_peak(&mut rested) - full).abs() < 1e-5);
}

#[test]
fn a_cancelled_or_unanchored_repeat_cannot_spring_in_midair() {
    let mut control = hanging();
    let mut game = hanging();
    for g in [&mut control, &mut game] {
        g.set_jump(CORAL, true);
        g.set_jump(CORAL, false);
        g.step();
    }
    game.set_jump(CORAL, true);
    game.clear_jump(CORAL);
    for _ in 0..12 {
        control.step();
        game.step();
    }
    assert_eq!(control.body_states(CORAL), game.body_states(CORAL));
    for g in [&mut control, &mut game] {
        g.clear_hands(CORAL);
    }
    game.set_jump(CORAL, true);
    game.set_jump(CORAL, false);
    game.step();
    control.step();
    for _ in 0..12 {
        control.step();
        game.step();
    }
    assert_eq!(control.body_states(CORAL), game.body_states(CORAL));
}

#[test]
fn an_expired_double_tap_window_does_not_add_a_spring_to_a_normal_pull() {
    let mut delayed = hanging();
    let mut control = hanging();
    delayed.set_jump(CORAL, true);
    delayed.set_jump(CORAL, false);
    for _ in 0..24 {
        delayed.step();
        control.step();
    }
    for _ in 0..18 {
        for g in [&mut delayed, &mut control] {
            g.set_jump(CORAL, true);
            g.step();
        }
        assert_eq!(delayed.body_states(CORAL), control.body_states(CORAL));
    }
}

#[test]
fn only_a_foot_within_reach_of_the_wall_braces_and_its_pelvis_takes_the_reaction() {
    use rapier3d::prelude::*;
    let mut game = wall_encounter();
    let (object, _, anchor) = game.grips.wall_anchor(CORAL, Hand::Left).unwrap();
    let landing = game
        .arena
        .as_ref()
        .unwrap()
        .landing(&game.world, object, anchor, Vector::zeros(), game.tick + 1)
        .unwrap();
    let bodies = game.fighters[0].bodies;
    let tuning = game.grips.mantle_tuning();
    let left = bodies[BodyPart::LeftFoot.index()];
    let right = bodies[BodyPart::RightFoot.index()];
    let hip = bodies[BodyPart::Pelvis.index()];
    let inward = landing.inward;
    // Isolate one pending brace from the hoist and gravity so its momentum can be measured.
    for (foot, gap) in [(left, 0.06), (right, 0.65)] {
        let at = landing.edge - Vector::y() * 0.85 - inward * (0.14 + gap);
        game.world.bodies[foot].set_position(Isometry::translation(at.x, at.y, at.z), true);
        game.world.bodies[foot].set_linvel(Vector::zeros(), true);
        game.world.bodies[foot].set_angvel(Vector::zeros(), true);
    }
    game.world
        .bodies
        .propagate_modified_body_positions_to_colliders(&mut game.world.colliders);
    let p = *game.world.bodies[hip].linvel();
    super::super::mantle_drive::brace_feet(&mut game.world, &bodies, &landing, tuning);
    let foot_impulse = game.world.bodies[left].linvel() * game.world.bodies[left].mass();
    assert!(
        foot_impulse.dot(&inward) > 0.1
            && foot_impulse.norm() <= tuning.foot_brace_force_n * crate::TICK_SECONDS + 1e-5
    );
    assert_eq!(*game.world.bodies[right].linvel(), Vector::zeros());
    let reaction = (game.world.bodies[hip].linvel() - p) * game.world.bodies[hip].mass();
    assert!((foot_impulse + reaction).norm() < 1e-5);
}

#[test]
fn a_double_pressed_free_hand_punches_once_and_catches_higher_on_the_wall() {
    let height = |double: bool| {
        let mut g = wall_encounter();
        for _ in 0..10 {
            g.step();
        }
        g.set_hand(CORAL, Hand::Right, true);
        if double {
            g.set_hand(CORAL, Hand::Right, false);
        }
        g.step();
        let swing = g.hand_state(CORAL, Hand::Right).attack_id;
        if double {
            g.set_hand(CORAL, Hand::Right, true);
        }
        for _ in 0..90 {
            g.step();
            assert_eq!(g.hand_state(CORAL, Hand::Right).attack_id, swing);
            assert!(g.grips.wall_anchor(CORAL, Hand::Left).is_some());
            if let Some((_, wall, palm)) = g.grips.wall_anchor(CORAL, Hand::Right) {
                return (g.world.bodies[wall].position() * palm).y;
            }
        }
        panic!("free hand missed the wall; double press {double}");
    };
    let ordinary = height(false);
    let high = height(true);
    assert!(
        high > ordinary + 0.07,
        "ordinary hold {ordinary}, punch-grab {high}"
    );
}

#[test]
fn a_punch_grab_belongs_to_one_hand_and_ends_on_release_or_focus_loss() {
    let mut g = wall_encounter();
    for clear in [false, true] {
        g.set_hand(CORAL, Hand::Right, true);
        g.set_hand(CORAL, Hand::Right, false);
        g.set_hand(CORAL, Hand::Right, true);
        assert!(g.fighters[0].hands.punch_grab(Hand::Right));
        assert!(!g.fighters[0].hands.punch_grab(Hand::Left));
        if clear {
            g.clear_hands(CORAL);
        } else {
            g.set_hand(CORAL, Hand::Right, false);
        }
        assert!(!g.fighters[0].hands.punch_grab(Hand::Right));
    }
}
