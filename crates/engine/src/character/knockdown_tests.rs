use super::poise::tests::trunk_up;
use super::punch_drive_tests::facing;
use super::*;
use crate::{Consciousness, Hand};

/// Keep tapping alternate hands at an opponent that does nothing, re-closing the
/// gap each time knockback opens it, until the opponent goes down. Returns the
/// swings thrown and the hits that landed.
fn punch_until_down(d: &mut Duel, limit: u32) -> Option<(u32, u32)> {
    let (a, b) = (FighterId::First, FighterId::Second);
    let mut punches = 0;
    let mut landed = 0;
    for tick in 0..limit {
        let me = d.body_states(a)[crate::BodyPart::Pelvis.index()]
            .state
            .position;
        let them = d.body_states(b)[crate::BodyPart::Pelvis.index()]
            .state
            .position;
        let (x, z) = (them[0] - me[0], them[2] - me[2]);
        let gap = x.hypot(z);
        let walk = if gap > 0.55 {
            [x / gap, z / gap]
        } else {
            [0., 0.]
        };
        d.set_input(a, walk, false).unwrap();
        if tick % 26 == 0 && gap < 0.7 {
            let hand = if punches % 2 == 0 {
                Hand::Left
            } else {
                Hand::Right
            };
            d.set_hand(a, hand, true);
            d.set_hand(a, hand, false);
            punches += 1;
        }
        d.step();
        landed += d.hits().iter().filter(|h| h.defender == b).count() as u32;
        if d.consciousness_changes()
            .contains(&(b, Consciousness::KnockedOut))
        {
            return Some((punches, landed));
        }
    }
    None
}

#[test]
fn repeated_punches_knock_a_fighter_down_and_each_knockdown_lasts_longer() {
    let mut d = facing(0.55, 0.);
    let b = FighterId::Second;
    let mut downs = Vec::new();
    for _ in 0..2 {
        let (punches, landed) = punch_until_down(&mut d, 1800).expect("punches never knocked down");
        // Hidden health plus a 40-point single-hit knockdown: a few landed hits.
        // Count landed hits, not swings: this crude chase throws many off line.
        assert!(
            (2..=8).contains(&landed),
            "took {landed} hits in {punches} swings"
        );
        let start = d.tick();
        let mut lowest: f32 = 1.;
        while d.vitals(b).phase == Consciousness::KnockedOut {
            d.set_input(FighterId::First, [0., 0.], false).unwrap();
            d.step();
            lowest = lowest.min(trunk_up(&d, b));
        }
        assert!(lowest < 0.5, "knocked-out fighter stayed up at {lowest}");
        downs.push(d.tick() - start);
        // Let the fighter wake and stand before the next exchange.
        for _ in 0..240 {
            d.step();
        }
        assert_eq!(d.vitals(b).phase, Consciousness::Active);
        assert!(trunk_up(&d, b) > 0.8, "never stood back up");
    }
    assert!(downs[1] > downs[0], "knockdowns lasted {downs:?}");
}

#[test]
fn a_headbutt_to_the_back_knocks_down_in_one_hit() {
    let mut d = facing(0.45, 0.);
    // Turn the defender around so the attacker faces its back.
    let b = FighterId::Second;
    let turn = Rotation::from_axis_angle(&Vector::y_axis(), std::f32::consts::PI);
    let pivot =
        *d.world.bodies[d.fighters[1].bodies[crate::BodyPart::Pelvis.index()]].translation();
    for handle in d.fighters[1].bodies {
        let body = &mut d.world.bodies[handle];
        let at = turn * (body.translation() - pivot) + pivot;
        body.set_position(
            Isometry::from_parts(at.into(), turn * body.rotation()),
            true,
        );
    }
    for _ in 0..20 {
        d.step();
    }
    d.set_headbutt(FighterId::First, true);
    d.set_headbutt(FighterId::First, false);
    let mut hits = Vec::new();
    for _ in 0..40 {
        d.step();
        hits.extend_from_slice(d.hits());
        if d.vitals(b).phase == Consciousness::KnockedOut {
            break;
        }
    }
    assert_eq!(hits.len(), 1, "{hits:?}");
    // Judged from behind: the rear multiplier lifts it past the 40-point line.
    assert!(hits[0].damage >= 40., "{hits:?}");
    assert_eq!(d.vitals(b).phase, Consciousness::KnockedOut);
}

#[test]
fn both_fighters_stand_straight_again_after_a_headbutt_that_does_not_floor() {
    // In the browser both the headbutter and a defender it did not knock down
    // came to rest with legs tilted onto their heels, frozen 25-35 degrees off
    // vertical. Each must finish standing straight.
    let mut d = Duel::new(PhysicsConfig::default()).unwrap();
    for _ in 0..30 {
        d.step();
    }
    d.set_headbutt(FighterId::First, true);
    d.set_headbutt(FighterId::First, false);
    for _ in 0..240 {
        d.step();
    }
    for id in [FighterId::First, FighterId::Second] {
        if d.vitals(id).phase != Consciousness::Active {
            continue;
        }
        let pelvis = (d.world.bodies
            [d.fighters[id as usize].bodies[crate::BodyPart::Pelvis.index()]]
        .rotation()
            * Vector::y())
        .y;
        assert!(
            pelvis > 0.95 && trunk_up(&d, id) > 0.9,
            "{id:?} stayed at {pelvis}"
        );
    }
}

/// Knock Blue down with one strike and report the blow's damage and how far
/// Blue's pelvis travels horizontally in the next 45 ticks.
fn knockdown_travel(headbutt: bool, health: f32) -> (f32, f32) {
    let mut d = facing(0.5, 0.);
    let b = FighterId::Second;
    d.vitals[b as usize].health = health;
    let start =
        *d.world.bodies[d.fighters[1].bodies[crate::BodyPart::Pelvis.index()]].translation();
    if headbutt {
        d.set_headbutt(FighterId::First, true);
        d.set_headbutt(FighterId::First, false);
    } else {
        d.set_hand(FighterId::First, Hand::Left, true);
        d.set_hand(FighterId::First, Hand::Left, false);
    }
    let mut blow = 0.;
    let mut down_at = None;
    for _ in 0..90 {
        d.step();
        for h in d.hits() {
            blow = f32::max(blow, h.damage);
        }
        if down_at.is_none() && d.vitals(b).phase == Consciousness::KnockedOut {
            down_at = Some(d.tick());
        }
        if down_at.is_some_and(|t| d.tick() >= t + 45) {
            break;
        }
    }
    assert!(down_at.is_some(), "no knockdown (blow {blow})");
    let end = *d.world.bodies[d.fighters[1].bodies[crate::BodyPart::Pelvis.index()]].translation();
    (blow, (end.x - start.x).hypot(end.z - start.z))
}

#[test]
fn a_heavy_blow_launches_and_a_worn_down_fighter_crumples_in_place() {
    // A one-hit headbutt knockdown (about 45 points) sends the body flying.
    let (heavy, launched) = knockdown_travel(true, 100.);
    // A light punch that only finishes off a worn-down fighter folds it in place.
    let (light, crumpled) = knockdown_travel(false, 5.);
    assert!(heavy >= 42. && light < 42., "blows {heavy} and {light}");
    assert!(launched > 1.2, "launch travelled {launched}");
    assert!(crumpled < 0.4, "crumple travelled {crumpled}");
}

/// Peak head spin from one punch that does not knock down, and the head's
/// uprightness a second later.
fn head_snap(whip: bool) -> (f32, f32) {
    let mut d = facing(0.5, 0.);
    if !whip {
        d.combat.reactions.punch_whip_rad_s = [0.; 2];
    }
    d.set_hand(FighterId::First, Hand::Left, true);
    d.set_hand(FighterId::First, Hand::Left, false);
    let head = d.fighters[1].bodies[crate::BodyPart::Head.index()];
    let mut peak: f32 = 0.;
    for _ in 0..90 {
        d.step();
        peak = peak.max(d.world.bodies[head].angvel().norm());
    }
    assert_eq!(d.vitals(FighterId::Second).phase, Consciousness::Active);
    (peak, (d.world.bodies[head].rotation() * Vector::y()).y)
}

#[test]
fn a_punch_snaps_the_head_back_and_it_recovers() {
    let (snap, upright) = head_snap(true);
    let (plain, _) = head_snap(false);
    assert!(snap > 1.5 * plain, "head spin {snap} vs {plain}");
    assert!(upright > 0.9, "head stayed tipped at {upright}");
}
