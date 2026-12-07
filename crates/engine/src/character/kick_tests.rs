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
