use super::{punch_drive_tests::facing, *};
use crate::BodyPart;

fn body(game: &Duel, part: BodyPart) -> &RigidBody {
    &game.world.bodies[game.fighters[0].bodies[part.index()]]
}

#[test]
fn holding_still_sits_or_lies_back_and_release_allows_recovery() {
    for sit in [true, false] {
        let mut game = facing(6., 0.);
        let id = FighterId::First;
        if sit {
            game.set_jump(id, true)
        } else {
            game.set_kick(id, true)
        }
        for _ in 0..155 {
            game.step();
        }
        let pelvis = body(&game, BodyPart::Pelvis).translation().y;
        let chest = body(&game, BodyPart::Chest);
        let up = chest.rotation() * Vector::y();
        let facing_up = (chest.rotation() * -Vector::z()).y;
        assert!(game.fighters[0].posture.active());
        assert!(
            pelvis < 0.48,
            "sit {sit} pelvis {pelvis}, chest up {up}, face {facing_up}"
        );
        if sit {
            assert!(up.y > 0.6, "sitting up {up}");
        } else {
            assert!(facing_up > 0.65, "lying back {up} {facing_up}");
        }
        if sit {
            game.clear_jump(id)
        } else {
            game.clear_kick(id)
        }
        for _ in 0..235 {
            game.step();
        }
        assert!(!game.fighters[0].posture.active());
        assert!(
            body(&game, BodyPart::Chest).translation().y > 0.8,
            "sit {sit}, chest {:?}, feet {:?}, recovery {}",
            body(&game, BodyPart::Chest).translation(),
            game.fighters[0].walking.state.feet,
            game.fighters[0].walking.state.recovery_strength
        );
    }
}

#[test]
fn held_headbutt_crawls_face_down_and_a_running_entry_spends_the_run_up() {
    for running in [false, true] {
        let mut game = facing(8., 0.);
        let id = FighterId::First;
        game.set_input(id, [0., -1.], running).unwrap();
        if running {
            for _ in 0..48 {
                game.step();
            }
        }
        game.set_headbutt(id, true);
        let start = body(&game, BodyPart::Pelvis).translation().z;
        let mut slid = false;
        for _ in 0..90 {
            game.step();
            slid |= game.fighters[0].posture.sliding();
        }
        let chest = body(&game, BodyPart::Chest);
        let face = (chest.rotation() * -Vector::z()).y;
        let travelled = start - body(&game, BodyPart::Pelvis).translation().z;
        assert_eq!(slid, running, "travelled {travelled} facing {face}");
        assert!(
            face < -0.65 && travelled > 0.5,
            "running {running}: travelled {travelled}, facing {face}"
        );
        game.clear_headbutt(id);
        game.step();
        assert!(!game.fighters[0].posture.active());
    }
}

#[test]
fn a_stationary_jump_tap_launches_but_a_hold_or_cancel_keeps_the_feet_down() {
    let id = FighterId::First;
    for (hold, cancel, should_jump) in [
        (0, false, true),
        (5, false, true),
        (12, false, true),
        (5, true, false),
        (45, false, false),
    ] {
        let mut game = facing(4., 0.);
        let standing = body(&game, BodyPart::Pelvis).translation().y;
        let mut peak = standing;
        game.set_jump(id, true);
        for tick in 0..90 {
            if tick == hold {
                if cancel {
                    game.clear_jump(id);
                } else {
                    game.set_jump(id, false);
                }
            }
            game.step();
            peak = peak.max(body(&game, BodyPart::Pelvis).translation().y);
        }
        assert_eq!(
            peak - standing > 0.25,
            should_jump,
            "held {hold} cancel {cancel}, peak {peak}"
        );
    }
}
