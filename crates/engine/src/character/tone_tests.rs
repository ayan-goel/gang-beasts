use super::punch_drive_tests::facing;
use super::*;
use crate::{BodyPart, Hand};

/// Mean distance of hands and feet from the pelvis while knocked out, and the
/// peak arm spin while a standing fighter takes a punch.
fn measure(tone: bool) -> (f32, f32) {
    let mut d = facing(0.5, 0.);
    if !tone {
        d.combat.tone.knockout_effort = 0.;
        d.combat.tone.neck = [0.; 3];
        d.combat.tone.upper_arm = [0.; 3];
        d.combat.tone.forearm = [0.; 3];
        d.combat.tone.limb_angular_damping = 0.;
        d.combat.tone.trunk_angular_damping = 0.;
        d.presets.tone = d.combat.tone;
    }
    let b = FighterId::Second;
    d.set_hand(FighterId::First, Hand::Left, true);
    d.set_hand(FighterId::First, Hand::Left, false);
    let mut spin: f32 = 0.;
    for _ in 0..40 {
        d.step();
        for part in [BodyPart::LeftForearm, BodyPart::RightForearm] {
            let body = &d.world.bodies[d.fighters[1].bodies[part.index()]];
            spin = spin.max(body.angvel().norm());
        }
    }
    d.vitals[b as usize].advance(d.tick, 1000., &d.health_rules);
    let mut spread = 0.;
    let mut samples = 0.;
    for t in 0..150 {
        d.step();
        if t >= 90 {
            let pelvis =
                *d.world.bodies[d.fighters[1].bodies[BodyPart::Pelvis.index()]].translation();
            for part in [
                BodyPart::LeftHand,
                BodyPart::RightHand,
                BodyPart::LeftFoot,
                BodyPart::RightFoot,
            ] {
                spread += (d.world.bodies[d.fighters[1].bodies[part.index()]].translation()
                    - pelvis)
                    .norm();
                samples += 1.;
            }
        }
    }
    (spread / samples, spin)
}

#[test]
fn struck_arms_stay_held_and_a_knocked_out_body_crumples_compactly() {
    let (spread, spin) = measure(true);
    let (loose_spread, loose_spin) = measure(false);
    // Measured 4.0 vs 12.9 rad/s forearm spin and 0.54 vs 0.64 m limb spread.
    assert!(spin < 0.5 * loose_spin, "arm spin {spin} vs {loose_spin}");
    assert!(
        spread < loose_spread - 0.05,
        "spread {spread} vs {loose_spread}"
    );
}
