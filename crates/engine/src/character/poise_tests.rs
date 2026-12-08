use super::super::*;
use crate::{BodyPart, Consciousness, PhysicsConfig};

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

/// Scripted movement without strikes: approach, bump, circle, back off, run and
/// jump. Falls counted here have no hit, throw or ledge to explain them.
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
fn a_minute_of_bumping_running_and_jumping_never_topples_either_fighter() {
    let mut d = Duel::new(PhysicsConfig::default()).unwrap();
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
