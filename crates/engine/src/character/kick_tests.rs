use super::punch_drive_tests::facing;
use super::*;
use crate::{BodyPart, StrikeSource};

#[test]
fn kick_moves_the_foot_and_scores_only_one_physical_contact_per_press() {
    for (distance, expected) in [(0.45, 1), (0.6, 1), (1.5, 0)] {
        let mut game = facing(distance, 0.);
        let owner = FighterId::First;
        let start = game.body_states(owner)[BodyPart::LeftFoot.index()]
            .state
            .position;
        game.set_kick(owner, true);
        let mut hits = Vec::new();
        let mut travel = 0_f32;
        for i in 0..80 {
            game.step();
            if i == 0 {
                assert!(game.stamina(owner) < 99.);
            }
            let foot = game.body_states(owner)[BodyPart::LeftFoot.index()]
                .state
                .position;
            travel = travel.max(start[2] - foot[2]);
            hits.extend_from_slice(game.hits());
        }
        assert_eq!(hits.len(), expected, "distance {distance}: {hits:?}");
        // A close opponent arrests the kicking foot, so measure its full swing in open space.
        if expected == 0 {
            assert!(travel > 0.35, "free kick travel {travel}");
        }
        if let Some(hit) = hits.first() {
            assert_eq!(hit.source, StrikeSource::Kick);
            assert!(hit.damage > 0. && hit.damage < game.combat.hits.punch_damage);
        }
    }
}

#[test]
fn a_cancelled_kick_does_not_start_when_the_solver_resumes() {
    let mut game = facing(0.5, 0.);
    game.set_kick(FighterId::First, true);
    game.clear_kick(FighterId::First);
    for _ in 0..45 {
        game.step();
        assert!(game.hits().is_empty());
    }
    assert_eq!(game.stamina(FighterId::First), 100.);
}

#[test]
fn airborne_kick_commits_both_feet_and_a_missed_landing_costs_health() {
    let owner = FighterId::First;
    for (distance, connects) in [(0.6, true), (0.8, true), (1., true), (2.5, false)] {
        let mut game = facing(distance, 0.);
        game.set_jump(owner, true);
        game.set_jump(owner, false);
        for _ in 0..5 {
            game.step();
        }
        game.set_kick(owner, true);
        let mut hits = Vec::new();
        let mut dive = false;
        let mut lowest = 100_f32;
        let mut max_lean = 0_f32;
        for _ in 0..120 {
            game.step();
            dive |= game.fighters[0].kick.drop_attack().is_some();
            lowest = lowest.min(game.vitals(owner).health);
            let chest = &game.world.bodies[game.fighters[0].bodies[BodyPart::Chest.index()]];
            max_lean = max_lean.max((chest.rotation() * Vector::y()).angle(&Vector::y()));
            hits.extend_from_slice(game.hits());
        }
        assert!(dive && max_lean > 0.5);
        if connects {
            assert_eq!(hits.len(), 1, "both legs and hips share one hit: {hits:?}");
            assert_eq!(hits[0].source, StrikeSource::Dropkick);
            assert!(hits[0].damage >= 40.);
            assert_eq!(game.vitals(FighterId::Second).knockouts, 1);
            assert_eq!(lowest, 100.);
        } else {
            assert!(hits.is_empty());
            assert!(lowest < 95.);
            assert_eq!(game.vitals(FighterId::Second).health, 100.);
        }
    }
}

#[test]
fn a_quick_airborne_tap_cannot_launch_a_dropkick() {
    let mut game = facing(2., 0.);
    let id = FighterId::First;
    game.set_jump(id, true);
    game.set_jump(id, false);
    for _ in 0..6 {
        game.step();
    }
    game.set_kick(id, true);
    game.set_kick(id, false);
    for _ in 0..60 {
        game.step();
        assert!(game.fighters[0].kick.drop_attack().is_none());
    }
    assert_eq!(game.vitals(id).health, 100.);
}

#[test]
fn a_worn_down_fighter_can_knock_itself_out_on_a_missed_dropkick() {
    let id = FighterId::First;
    let mut game = facing(2.5, 0.);
    game.vitals[0].health = 4.;
    game.set_jump(id, true);
    game.set_jump(id, false);
    for _ in 0..5 {
        game.step();
    }
    game.set_kick(id, true);
    for _ in 0..100 {
        game.step();
        assert!(game.hits().is_empty());
        if game.vitals(id).phase == crate::Consciousness::KnockedOut {
            return;
        }
    }
    panic!("missed the opponent but never paid the landing cost");
}

#[test]
fn holding_kick_on_a_run_coasts_into_a_low_slide_then_returns_control() {
    let id = FighterId::First;
    let mut game = Duel::skyline(crate::PhysicsConfig::default()).unwrap();
    for _ in 0..60 {
        game.step();
    }
    game.set_input(id, [0., -1.], true).unwrap();
    for _ in 0..42 {
        game.step();
    }
    let hip = game.fighters[0].bodies[BodyPart::Pelvis.index()];
    let start = *game.world.bodies[hip].translation();
    game.set_kick(id, true);
    let mut coasting = 0;
    let mut lowest = start.y;
    for _ in 0..38 {
        game.step();
        if game.fighters[0].kick.sliding() && game.fighters[0].walking.state.acceleration == [0.; 3]
        {
            coasting += 1;
        }
        lowest = lowest.min(game.world.bodies[hip].translation().y);
        assert!(game.fighters[0].kick.drop_attack().is_none());
    }
    let distance = start.z - game.world.bodies[hip].translation().z;
    assert!(
        coasting > 15 && distance > 0.6 && lowest < start.y - 0.18,
        "coasting {coasting} ticks, travelled {distance}, hips {} to {lowest}",
        start.y
    );
    game.clear_kick(id);
    game.set_input(id, [1., 0.], false).unwrap();
    let before = game.world.bodies[hip].translation().x;
    for _ in 0..180 {
        game.step();
    }
    assert!(!game.fighters[0].kick.sliding());
    assert!(game.world.bodies[hip].translation().x > before + 1.);
}

#[test]
fn a_slide_requires_a_held_running_kick_and_clears_on_release_or_focus_loss() {
    let id = FighterId::First;
    for (running, hold, clear) in [
        (false, true, false),
        (true, false, false),
        (true, true, false),
        (true, true, true),
    ] {
        let mut g = Duel::skyline(crate::PhysicsConfig::default()).unwrap();
        for _ in 0..60 {
            g.step();
        }
        g.set_input(id, [0., -1.], running).unwrap();
        for _ in 0..42 {
            g.step();
        }
        g.set_kick(id, true);
        if !hold {
            g.set_kick(id, false);
        }
        for _ in 0..10 {
            g.step();
        }
        assert_eq!(g.fighters[0].kick.sliding(), running && hold);
        if clear {
            g.clear_kick(id);
        } else {
            g.set_kick(id, false);
        }
        assert!(!g.fighters[0].kick.sliding());
        for _ in 0..30 {
            g.step();
            assert!(!g.fighters[0].kick.sliding());
        }
    }
}

#[test]
fn charged_dropkick_requires_both_taps_and_scores_one_stronger_contact() {
    let id = FighterId::First;
    let run = |kick_tap: bool, jump_tap: bool, clear: bool| {
        let mut game = facing(0.8, 0.);
        if kick_tap {
            game.set_kick(id, true);
            game.set_kick(id, false);
        }
        if jump_tap {
            game.set_jump(id, true);
            game.set_jump(id, false);
        }
        if clear {
            game.clear_jump(id);
        }
        // The server can deliver complete taps between solver ticks, grouped by button.
        game.set_kick(id, true);
        game.set_jump(id, true);
        let mut hits = Vec::new();
        for _ in 0..100 {
            game.step();
            hits.extend_from_slice(game.hits());
        }
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].source, StrikeSource::Dropkick);
        hits[0].damage
    };
    let basic = run(false, false, false);
    assert!(run(true, true, false) > basic * 1.3);
    for damage in [
        run(true, false, false),
        run(false, true, false),
        run(true, true, true),
    ] {
        assert!((damage - basic).abs() < 0.01);
    }
}

#[test]
fn stale_or_partially_released_dropkick_chords_cannot_charge() {
    let id = FighterId::First;
    for (release_jump, pause) in [(false, 2), (true, 18), (true, 2)] {
        let mut game = facing(3., 0.);
        game.set_jump(id, true);
        game.set_kick(id, true);
        game.step();
        game.set_kick(id, false);
        if release_jump {
            game.set_jump(id, false);
        }
        for _ in 0..pause {
            game.step();
        }
        game.set_jump(id, true);
        game.set_kick(id, true);
        let mut charged = false;
        for _ in 0..60 {
            game.step();
            charged |= game.fighters[0]
                .kick
                .drop_attack()
                .is_some_and(|(_, scale)| scale > 1.);
        }
        assert_eq!(charged, release_jump && pause == 2);
    }
}

#[test]
fn a_sustained_running_kick_leaves_the_deck_once_and_release_cancels_the_windup() {
    let id = FighterId::First;
    for (release, stop) in [(false, false), (true, false), (false, true)] {
        let mut game = Duel::skyline(crate::PhysicsConfig::default()).unwrap();
        for _ in 0..60 {
            game.step();
        }
        game.set_input(id, [0., -1.], true).unwrap();
        for _ in 0..42 {
            game.step();
        }
        let hip = game.fighters[0].bodies[BodyPart::Pelvis.index()];
        game.set_kick(id, true);
        let mut start = None;
        let mut height = 0_f32;
        let mut distance = 0_f32;
        for tick in 1..=145 {
            if tick == 50 {
                if release {
                    game.set_kick(id, false);
                }
                if stop {
                    game.set_input(id, [0., -1.], false).unwrap();
                }
            }
            game.step();
            let pos = *game.world.bodies[hip].translation();
            let kick = &game.fighters[0].kick;
            if kick.launching() && kick.running_dive() {
                assert!(
                    start.is_none() && (60..=80).contains(&tick),
                    "launch at {tick}"
                );
                assert!(kick.drop_attack().unwrap().1 > 1.45);
                start = Some(pos);
            }
            if let Some(origin) = start {
                height = height.max(pos.y - origin.y);
                distance = distance.max(origin.z - pos.z);
            }
        }
        assert_eq!(start.is_some(), !release && !stop);
        if start.is_some() {
            assert!(
                height > 0.2 && distance > 1.,
                "height {height}, travel {distance}"
            );
        }
    }
}

#[test]
fn a_midair_headbutt_accelerates_the_existing_dropkick_once() {
    fn flight(press: bool, repeat: bool, cancel: bool) -> Vector<Real> {
        let mut game = facing(5., 0.);
        let id = FighterId::First;
        game.set_jump(id, true);
        game.set_jump(id, false);
        for _ in 0..5 {
            game.step();
        }
        game.set_kick(id, true);
        for _ in 0..12 {
            game.step();
            if game.fighters[0].kick.drop_attack().is_some()
                && !game.fighters[0].walking.state.feet.contains(&true)
            {
                break;
            }
        }
        let attack = game.fighters[0].kick.drop_attack().unwrap();
        let hip = game.fighters[0].bodies[BodyPart::Pelvis.index()];
        let start = *game.world.bodies[hip].translation();
        for tick in 0..8 {
            if press && (tick == 0 || repeat) {
                game.set_headbutt(id, true);
                game.set_headbutt(id, false);
                if cancel {
                    game.clear_headbutt(id);
                }
            }
            game.step();
            assert_eq!(game.fighters[0].kick.drop_attack(), Some(attack));
            assert_eq!(game.fighters[0].headbutt.attack_id, 0);
        }
        game.world.bodies[hip].translation() - start
    }
    let ordinary = flight(false, false, false);
    let boosted = flight(true, false, false);
    assert!(
        (ordinary.z - boosted.z) > 0.20,
        "{ordinary:?} to {boosted:?}"
    );
    assert!((ordinary.y - boosted.y).abs() < 0.03);
    assert_eq!(boosted, flight(true, true, false));
    assert_eq!(ordinary, flight(true, false, true));
}

#[test]
fn ordered_airborne_taps_slide_on_touchdown_and_clear_on_release() {
    let run = |keep_jump: bool| {
        let id = FighterId::First;
        let mut game = facing(8., 0.);
        let hip = game.fighters[0].bodies[BodyPart::Pelvis.index()];
        game.set_jump(id, true);
        game.set_jump(id, false);
        for _ in 0..5 {
            game.step();
        }
        game.set_kick(id, true);
        game.set_kick(id, false);
        game.step();
        game.set_jump(id, true);
        game.set_kick(id, true);
        let mut slide_tick = None;
        let mut contact_id = None;
        let mut positions = Vec::new();
        for t in 0..75 {
            if t == 10 && !keep_jump {
                game.set_jump(id, false);
            }
            game.step();
            positions.push(game.world.bodies[hip].translation().z);
            let kick = &game.fighters[0].kick;
            if let Some((attack, _)) = kick.drop_attack() {
                assert_eq!(*contact_id.get_or_insert(attack), attack);
            }
            if kick.sliding() && slide_tick.is_none() {
                assert!(t > 10 && kick.drop_rules().is_none());
                slide_tick = Some(t);
            }
        }
        game.clear_kick(id);
        assert!(!game.fighters[0].kick.sliding());
        (positions, slide_tick)
    };
    let (slide, touchdown) = run(true);
    let (normal, cancelled) = run(false);
    let ground = touchdown.expect("touchdown should start a slide");
    assert_eq!(cancelled, None);
    assert_eq!(slide[..=ground], normal[..=ground]);
    assert!(normal[ground + 8] - slide[ground + 8] > 0.2);
}

#[test]
fn a_grounded_kick_hold_then_jump_turns_the_fighter_over_and_kicks_upward() {
    let run = |held_ticks, advancing, cancel| {
        let mut game = facing(6., 0.);
        let id = FighterId::First;
        game.set_kick(id, true);
        for _ in 0..held_ticks {
            game.step();
        }
        if advancing {
            game.set_input(id, [0., -1.], false).unwrap();
        }
        game.set_jump(id, true);
        if cancel {
            game.clear_jump(id);
        }
        let mut power = None;
        let mut min_up = 1_f32;
        let mut foot_height = 0_f32;
        for _ in 0..60 {
            game.step();
            let f = &game.fighters[0];
            if let Some(direction) = f.kick.flip_strike_direction() {
                assert!(direction.y > 0.8);
                if let Some((_, scale)) = f.kick.drop_attack() {
                    power = Some(scale);
                }
            }
            let chest = &game.world.bodies[f.bodies[BodyPart::Chest.index()]];
            min_up = min_up.min((chest.rotation() * Vector::y()).y);
            let foot = &game.world.bodies[f.bodies[BodyPart::LeftFoot.index()]];
            foot_height = foot_height.max(foot.translation().y - chest.translation().y);
        }
        (power, min_up, foot_height)
    };
    let (power, up, height) = run(30, false, false);
    assert_eq!(power, Some(1.));
    assert!(
        up < -0.45 && height > 0.15,
        "chest up {up}, foot over chest {height}"
    );
    let forward = run(30, true, false).0.unwrap();
    assert!(forward < power.unwrap());
    assert_eq!(run(18, false, false).0, None);
    assert_eq!(run(30, false, true).0, None);
}
