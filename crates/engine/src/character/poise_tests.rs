use super::super::*;
use crate::{BodyPart, Consciousness, Hand, PhysicsConfig};

pub(in crate::character) fn trunk_up(d: &Duel, id: FighterId) -> f32 {
    [BodyPart::Pelvis, BodyPart::Chest, BodyPart::Head]
        .map(|p| {
            (d.world.bodies[d.fighters[id as usize].bodies[p.index()]].rotation() * Vector::y()).y
        })
        .into_iter()
        .fold(1.0_f32, f32::min)
}

fn pelvis(d: &Duel, id: FighterId) -> Vector<Real> {
    *d.world.bodies[d.fighters[id as usize].bodies[BodyPart::Pelvis.index()]].translation()
}

/// Scripted brawling without contact damage: approach, bump, circle, back off,
/// run, jump and swing at air. Falls counted here have no hit to explain them.
fn wander(d: &mut Duel, ticks: u32) -> ([u32; 2], u32) {
    let ids = [FighterId::First, FighterId::Second];
    let mut fallen = [false; 2];
    let mut falls = [0; 2];
    let mut hits = 0;
    for tick in 0..ticks {
        for (i, &id) in ids.iter().enumerate() {
            let other = pelvis(d, ids[1 - i]);
            let me = pelvis(d, id);
            let toward = vector![other.x - me.x, other.z - me.z]
                .try_normalize(1e-3)
                .unwrap_or(vector![0., -1.]);
            let side = vector![-toward.y, toward.x];
            let phase = (tick / 45 + 3 * i as u32) % 8;
            let home = vector![-me.x, -me.z];
            let dir = if home.norm() > 3. {
                home.normalize()
            } else {
                match phase {
                    0 | 1 => toward,
                    2 => side,
                    3 => -side,
                    4 => -toward,
                    5 => toward,
                    6 => vector![0., 0.],
                    _ => side * 0.7 + toward * 0.7,
                }
            };
            d.set_input(id, [dir.x, dir.y], phase == 3 || phase == 5)
                .unwrap();
            let swing = tick % 37 < 2;
            d.set_hand(
                id,
                if tick % 74 < 37 {
                    Hand::Left
                } else {
                    Hand::Right
                },
                swing,
            );
            if !swing {
                d.set_hand(id, Hand::Left, false);
                d.set_hand(id, Hand::Right, false);
            }
            // Jumping onto the other fighter's head and sliding off is a real fall,
            // so jumps happen only with room to land.
            let apart = vector![other.x - me.x, other.z - me.z].norm() > 1.5;
            d.set_jump(id, apart && tick % 300 == 150 + 40 * i as u32);
        }
        d.step();
        hits += d.hits().len() as u32;
        for (i, &id) in ids.iter().enumerate() {
            let up = trunk_up(d, id);
            if !fallen[i] && up < 0.5 {
                eprintln!("fall {id:?} tick {tick} y {:.2} feet {:?} jumping {}", pelvis(d, id).y, d.fighters[i].walking.state.feet, d.fighters[i].walking.jumping());
                fallen[i] = true;
                falls[i] += 1;
            }
            if fallen[i] && up > 0.95 {
                fallen[i] = false;
            }
        }
    }
    (falls, hits)
}

#[test]
fn a_minute_of_contact_without_damage_never_topples_either_fighter() {
    let mut d = Duel::new(PhysicsConfig::default()).unwrap();
    // Damage is disabled so any fall has no knockdown to explain it.
    for v in &mut d.vitals {
        v.health = f32::INFINITY;
    }
    let (falls, hits) = wander(&mut d, 3600);
    assert_eq!(
        falls,
        [0, 0],
        "unprovoked falls with {hits} incidental hits"
    );
}

#[test]
fn a_hard_shove_still_topples_a_standing_fighter() {
    let mut d = Duel::new(PhysicsConfig::default()).unwrap();
    for _ in 0..60 {
        d.step();
    }
    let id = FighterId::First;
    let chest = d.fighters[0].bodies[BodyPart::Chest.index()];
    let head = d.fighters[0].bodies[BodyPart::Head.index()];
    // 120 N·s is a whole-rig 3 m/s change, roughly a running body check. Without
    // the assist a 30 N·s nudge topples the rig; with it, this still must.
    d.world.bodies[chest].apply_impulse(vector![0., 0., 92.], true);
    d.world.bodies[head].apply_impulse(vector![0., 0., 28.], true);
    let mut lowest: f32 = 1.;
    for _ in 0..90 {
        d.step();
        lowest = lowest.min(trunk_up(&d, id));
    }
    assert!(lowest < 0.5, "shove left the trunk at up.y {lowest}");
}

#[test]
fn knocked_out_fighters_receive_no_upright_assist() {
    let mut d = Duel::new(PhysicsConfig::default()).unwrap();
    for _ in 0..60 {
        d.step();
    }
    let id = FighterId::Second;
    d.vitals[id as usize].advance(d.tick, 1000., &d.health_rules);
    assert_eq!(d.vitals(id).phase, Consciousness::KnockedOut);
    let mut lowest: f32 = 1.;
    for _ in 0..150 {
        d.step();
        lowest = lowest.min(trunk_up(&d, id));
    }
    assert!(lowest < 0.5, "a limp fighter stayed up at {lowest}");
}

#[test]
#[ignore]
fn dbg_encounter() {
    use crate::{BodyPart, Hand};
    let owner = FighterId::First;
    let mut duel = Duel::new(crate::PhysicsConfig::default()).unwrap();
    duel.set_input(owner, [-0.5, -1.], false).unwrap();
    duel.set_hand(owner, Hand::Right, true);
    for tick in 0..150 {
        if tick == 25 {
            duel.set_hand(owner, Hand::Left, true);
        }
        duel.step();
        let up = |id: FighterId| (duel.world.bodies[duel.fighters[id as usize].bodies[BodyPart::Chest.index()]].rotation() * Vector::y()).y;
        let p = |id: FighterId| *duel.world.bodies[duel.fighters[id as usize].bodies[BodyPart::Pelvis.index()]].translation();
        if tick % 5 == 0 { eprintln!("t {tick} upA {:.2} upB {:.2} A ({:.2},{:.2}) B ({:.2},{:.2}) L {:?} R {:?} gl {} gr {}", up(owner), up(owner.opponent()), p(owner).x, p(owner).z, p(owner.opponent()).x, p(owner.opponent()).z, duel.hand_state(owner, Hand::Left).phase, duel.hand_state(owner, Hand::Right).phase, duel.grip(owner, Hand::Left).is_some(), duel.grip(owner, Hand::Right).is_some()); }
    }
}

#[test]
#[ignore]
fn dbg_mantle_7083() {
    use crate::{BodyPart, Hand};
    let coral = FighterId::First;
    let mut game = Duel::skyline(crate::PhysicsConfig::default()).unwrap();
    for tick in 0..7300 {
        match tick {
            6800 => game.set_input(coral, [-1., 0.], false).unwrap(),
            7050 => game.set_input(coral, [1., 0.], false).unwrap(),
            7083 => game.set_input(coral, [0., 0.], false).unwrap(),
            7160 => { for hand in [Hand::Left, Hand::Right] { game.set_hand(coral, hand, true); } }
            _ => {}
        }
        game.step();
        if tick >= 7190 && tick % 3 == 0 {
            let f = &game.fighters[0];
            let up = (game.world.bodies[f.bodies[BodyPart::Chest.index()]].rotation() * Vector::y()).y;
            let p = game.world.bodies[f.bodies[BodyPart::Pelvis.index()]].translation();
            let lh = game.world.bodies[f.bodies[BodyPart::LeftHand.index()]].translation();
            let rh = game.world.bodies[f.bodies[BodyPart::RightHand.index()]].translation();
            eprintln!("t {tick} up {up:.2} pelvis ({:.2},{:.2},{:.2}) L ({:.2},{:.2},{:.2}) R ({:.2},{:.2},{:.2}) feet {:?} grips {:?} {:?}", p.x,p.y,p.z, lh.x,lh.y,lh.z, rh.x,rh.y,rh.z, f.walking.state.feet, game.arena_grip(coral, Hand::Left), game.arena_grip(coral, Hand::Right));
        }
    }
}
