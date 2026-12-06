use super::punch_drive_tests::facing;
use super::*;
use crate::{BodyPart, Hand};

fn pelvis(d: &Duel, id: FighterId) -> Vector<Real> {
    *d.world.bodies[d.fighters[id as usize].bodies[BodyPart::Pelvis.index()]].translation()
}

/// Walk up to a knocked-out opponent, grab it with both hands and start lifting.
pub(super) fn lifted_victim() -> Duel {
    let mut d = facing(0.5, 0.);
    let (a, b) = (FighterId::First, FighterId::Second);
    d.vitals[b as usize].advance(d.tick, 1000., &d.health_rules);
    for _ in 0..40 {
        d.step();
    }
    for hand in [Hand::Left, Hand::Right] {
        d.set_hand(a, hand, true);
    }
    for _ in 0..240 {
        // Walk up to the limp body, then stand over it while reaching down.
        let me = pelvis(&d, a);
        let them = pelvis(&d, b);
        let (x, z) = (them.x - me.x, them.z - me.z);
        let gap = x.hypot(z);
        let walk = if gap > 0.6 {
            [x / gap, z / gap]
        } else {
            [0., 0.]
        };
        d.set_input(a, walk, false).unwrap();
        d.step();
        if [Hand::Left, Hand::Right]
            .iter()
            .all(|&h| d.grip(a, h).is_some())
        {
            break;
        }
    }
    d.set_input(a, [0., 0.], false).unwrap();
    assert!(
        [Hand::Left, Hand::Right]
            .iter()
            .all(|&h| d.grip(a, h).is_some()),
        "both hands should hold the limp opponent"
    );
    d.set_lift(a, true);
    d
}

/// Lift until the body is overhead, then let go (with or without the lift still held) and
/// report the lift height reached and the horizontal travel after release.
fn lift_and_release(keep_lifting: bool) -> (f32, f32, f32) {
    let mut d = lifted_victim();
    let (a, b) = (FighterId::First, FighterId::Second);
    let mut raised = f32::NEG_INFINITY;
    // Release as a player would: once the body is held well off the floor, or after 2.5 s.
    for _ in 0..150 {
        d.step();
        raised = raised.max(pelvis(&d, b).y - pelvis(&d, a).y);
        if pelvis(&d, b).y - pelvis(&d, a).y > 0.25 {
            break;
        }
        // The lifter must carry the weight without toppling. The chest starts the
        // lift bent over the body, so judge the hips.
        let hips =
            d.world.bodies[d.fighters[0].bodies[BodyPart::Pelvis.index()]].rotation() * Vector::y();
        assert!(hips.y > 0.5, "lifter toppled under the load");
    }
    d.set_lift(a, keep_lifting);
    let before = pelvis(&d, b);
    for hand in [Hand::Left, Hand::Right] {
        d.set_hand(a, hand, false);
    }
    let tumble = d.poise[b as usize].tumble;
    for _ in 0..60 {
        d.step();
    }
    let moved = pelvis(&d, b) - before;
    (raised, moved.x.hypot(moved.z), f32::from(tumble))
}

#[test]
fn a_knocked_out_fighter_can_be_picked_up_and_thrown() {
    let (raised, thrown, tumble) = lift_and_release(true);
    // Lifted from the floor to above the lifter's hips: before stooping, hands
    // never got below about 0.6 m and a limp body could not be held at all.
    assert!(raised > 0.25, "only raised {raised}");
    assert!(thrown > 2., "throw travelled {thrown}");
    assert!(tumble > 0.);
    let (_, dropped, no_tumble) = lift_and_release(false);
    assert!(dropped < 1.2, "a plain release travelled {dropped}");
    assert_eq!(no_tumble, 0.);
}
