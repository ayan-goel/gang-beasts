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
