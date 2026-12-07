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
