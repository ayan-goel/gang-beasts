use super::super::punch_drive_tests::facing;
use super::super::*;
use crate::{BodyPart, Hand};

fn pelvis_z(d: &Duel, id: FighterId) -> f32 {
    d.world.bodies[d.fighters[id as usize].bodies[BodyPart::Pelvis.index()]]
        .translation()
        .z
}

fn trunk_up(d: &Duel, id: FighterId) -> f32 {
    super::super::poise::tests::trunk_up(d, id)
}

/// Strike once from 0.5 m and report how far the defender was driven back,
/// its lowest trunk posture and whether it stayed on its feet afterward.
fn struck(headbutt: bool, reactions: bool) -> (f32, f32, f32, f32) {
    let mut d = facing(if headbutt { 0.45 } else { 0.5 }, 0.);
    if !reactions {
        d.combat.reactions.punch_knockback_n_s = 0.;
        d.combat.reactions.headbutt_knockback_n_s = 0.;
        d.combat.reactions.punch_stagger = 0.;
        d.combat.reactions.headbutt_stagger = 0.;
    }
    let b = FighterId::Second;
    let start = pelvis_z(&d, b);
    if headbutt {
        d.set_headbutt(FighterId::First, true);
        d.set_headbutt(FighterId::First, false);
    } else {
        d.set_hand(FighterId::First, Hand::Left, true);
        d.set_hand(FighterId::First, Hand::Left, false);
    }
    let mut damage = 0.;
    let mut lowest: f32 = 1.;
    for _ in 0..90 {
        d.step();
        damage += d.hits().iter().map(|h| h.damage).sum::<f32>();
        lowest = lowest.min(trunk_up(&d, b));
    }
    // Fighter Second faces +z, so being driven back is toward -z.
    (start - pelvis_z(&d, b), lowest, trunk_up(&d, b), damage)
}

#[test]
fn a_landed_punch_drives_the_defender_back_without_flooring_them() {
    let (pushed, lowest, settled, damage) = struck(false, true);
    let (baseline, ..) = struck(false, false);
    assert!(damage > 0.);
    assert!(pushed > baseline + 0.05, "bounce {pushed} vs {baseline}");
    // A shoved stance can stay split until the fighter next steps, which holds
    // the pelvis at up to about 30 degrees; that is still on its feet.
    assert!(
        lowest > 0.5 && settled > 0.8,
        "one punch floored: {lowest} {settled}"
    );
}

#[test]
fn a_headbutt_drives_the_defender_further_than_a_punch() {
    let (punch, ..) = struck(false, true);
    let (butt, _, _, damage) = struck(true, true);
    assert!(damage > 0.);
    assert!(butt > punch, "headbutt {butt} vs punch {punch}");
}
