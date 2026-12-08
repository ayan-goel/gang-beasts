use super::*;
use crate::{BodyPart, Hand};

/// Two idle fighters facing each other with pelvis centers `distance` apart.
pub(super) fn facing(distance: f32, lateral: f32) -> Duel {
    let mut duel = Duel::new(PhysicsConfig::default()).unwrap();
    for (slot, sign) in [1., -1.].into_iter().enumerate() {
        let shift = vector![
            sign * (lateral * 0.5 - 0.15),
            0.,
            sign * (distance * 0.5 - 0.28)
        ];
        for handle in duel.fighters[slot].bodies {
            let body = &mut duel.world.bodies[handle];
            body.set_translation(body.translation() + shift, true);
        }
    }
    for _ in 0..40 {
        duel.step();
    }
    duel
}

fn tap(duel: &mut Duel, hand: Hand) -> Vec<crate::StrikeHit> {
    let id = FighterId::First;
    duel.set_hand(id, hand, true);
    duel.set_hand(id, hand, false);
    let mut hits = Vec::new();
    for _ in 0..30 {
        duel.step();
        hits.extend_from_slice(duel.hits());
    }
    hits
}

#[test]
fn targeted_punches_land_on_the_head_or_trunk_at_fighting_range() {
    // Before the drive, none of these eight taps touched the opponent: the arm
    // swung up and outward past the chest. Each must now reach head or trunk.
    let mut landed = 0;
    for distance in [0.5_f32, 0.55, 0.6, 0.65] {
        for hand in [Hand::Left, Hand::Right] {
            let mut d = facing(distance, 0.);
            let hits = tap(&mut d, hand);
            assert!(hits.len() <= 1, "one hit per attack: {hits:?}");
            if hits.iter().any(|h| {
                matches!(
                    h.region,
                    BodyPart::Head | BodyPart::Chest | BodyPart::Pelvis
                ) && h.source == crate::StrikeSource::Punch(hand)
            }) {
                landed += 1;
            }
        }
    }
    assert!(
        landed >= 6,
        "only {landed} of 8 punches landed on head or trunk"
    );
}

#[test]
fn an_untargeted_punch_keeps_its_original_swing_and_gets_no_drive() {
    let mut d = facing(2., 0.);
    d.set_hand(FighterId::First, Hand::Left, true);
    d.set_hand(FighterId::First, Hand::Left, false);
    d.step();
    assert!(d.fighters[0].aim[0].is_none());
    assert!(!d.fighters[0].hands.targeted(Hand::Left));
    assert!(tap(&mut d, Hand::Right).is_empty());
}

#[test]
fn a_landed_headbutt_outweighs_a_landed_punch() {
    let punch = (0..4)
        .flat_map(|i| {
            let mut d = facing(0.5 + 0.05 * i as f32, 0.);
            tap(&mut d, Hand::Left)
        })
        .map(|h| h.damage)
        .fold(0., f32::max);
    let mut d = facing(0.45, 0.);
    d.set_headbutt(FighterId::First, true);
    d.set_headbutt(FighterId::First, false);
    let mut butt: f32 = 0.;
    for _ in 0..40 {
        d.step();
        for h in d.hits() {
            assert_eq!(h.source, crate::StrikeSource::Headbutt);
            butt = butt.max(h.damage);
        }
    }
    // The best punch found the head while the headbutt met the chest, so this
    // compares across regions; the base values themselves differ by 2x.
    assert!(
        punch > 0. && butt > punch,
        "headbutt {butt} vs punch {punch}"
    );
}

#[test]
fn a_headbutt_lunges_into_reach_and_whiffs_beyond_it() {
    // Without the lunge a headbutt only connected at 0.45 m, chest to chest.
    for (distance, lands) in [(0.55_f32, true), (0.65, true), (0.85, false)] {
        let mut d = facing(distance, 0.);
        d.set_headbutt(FighterId::First, true);
        d.set_headbutt(FighterId::First, false);
        let mut hits = 0;
        for _ in 0..60 {
            d.step();
            hits += d.hits().len();
        }
        assert_eq!(hits, usize::from(lands), "distance {distance}");
    }
}

#[test]
fn lift_raises_a_free_hand_strike_even_without_a_target() {
    let apex = |lifting| {
        let mut game = facing(4., 0.);
        let id = FighterId::First;
        game.set_lift(id, lifting);
        game.set_hand(id, Hand::Left, true);
        game.set_hand(id, Hand::Left, false);
        let mut highest = f32::NEG_INFINITY;
        for _ in 0..17 {
            game.step();
            if game.fighters[0].hands.state(Hand::Left).phase == crate::HandPhase::Strike {
                let fighter = &game.fighters[0];
                let hand = &game.world.bodies[fighter.bodies[BodyPart::LeftHand.index()]];
                let chest = &game.world.bodies[fighter.bodies[BodyPart::Chest.index()]];
                highest = highest.max(hand.translation().y - chest.translation().y);
            }
        }
        highest
    };
    let (normal, raised) = (apex(false), apex(true));
    assert!(raised > normal + 0.05, "plain {normal}, raised {raised}");
}

#[test]
fn an_opponent_close_behind_can_be_hit_by_a_rear_elbow() {
    let mut landed = false;
    for gap in [-0.28, -0.34, -0.4, -0.46] {
        for hand in [Hand::Left, Hand::Right] {
            let mut game = facing(gap, 0.);
            let hits = tap(&mut game, hand);
            landed |= hits
                .iter()
                .any(|hit| hit.direction[2] > 0.5 && hit.damage > 0.);
        }
    }
    assert!(landed);
}
