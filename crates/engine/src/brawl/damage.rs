//! Collision-scaled damage.
//!
//! Gang Beasts damages on every collision in proportion to impact force, with
//! attacks working as a multiplier on the striking part and weak points taking
//! more (wiki "K.O. mechanic"; patch 0.5.0; research §2 and §5). We read the
//! solved contact impulse of each collider pair for the step, so a fist that
//! lands at speed on a head scores high and leaning on someone scores nothing.

use super::{Duel, FighterId, StrikeHit, StrikeSource};
use crate::{BodyPart, Consciousness, Hand, combat::BodyMotion};

/// Which hand, if any, a part belongs to as a striking surface. The forearm
/// counts too: a hooked punch often lands with it.
fn punching_hand(part: BodyPart) -> Option<Hand> {
    match part {
        BodyPart::LeftHand | BodyPart::LeftForearm => Some(Hand::Left),
        BodyPart::RightHand | BodyPart::RightForearm => Some(Hand::Right),
        _ => None,
    }
}

impl Duel {
    fn region_multiplier(&self, part: BodyPart) -> f32 {
        let d = &self.brawl.damage;
        match part {
            BodyPart::Head => d.head,
            BodyPart::Chest => d.chest,
            // Stomach and crotch are weak points alongside the head.
            BodyPart::Pelvis => d.pelvis,
            BodyPart::LeftHand | BodyPart::RightHand | BodyPart::LeftFoot | BodyPart::RightFoot => {
                d.extremity
            }
            _ => d.limb,
        }
    }

    pub(super) fn capture_motion(&self) -> Vec<[BodyMotion; 15]> {
        if self.fighters.iter().all(|f| {
            !f.hands.iter().any(|a| a.striking()) && !f.active_move.is_some_and(|m| m.striking())
        }) {
            return Vec::new();
        }
        self.fighters
            .iter()
            .map(|f| {
                f.beast
                    .body
                    .parts
                    .map(|h| BodyMotion::sample(&self.world.bodies[h]))
            })
            .collect()
    }

    pub(super) fn resolve_damage(&mut self, motion: &[[BodyMotion; 15]]) -> [f32; 8] {
        let mut damage = [0.0; 8];
        let d = &self.brawl.damage;
        // Rapier already retains solved impulses for this step. Reading the pairs
        // avoids a callback queue and preserves the local points for speed estimates.
        for pair in self
            .world
            .narrow_phase
            .contact_pairs()
            .filter(|p| p.has_any_active_contact)
        {
            let impulse = pair.total_impulse_magnitude();
            if impulse <= 0. {
                continue;
            }
            let a = self.owners.get(&pair.collider1).copied();
            let b = self.owners.get(&pair.collider2).copied();
            let (Some(a), Some(b)) = (a, b) else {
                if let Some((slot, part)) = a.or(b) {
                    // The invisible support is not a prop and cannot deal impact damage.
                    let other = if a.is_some() {
                        pair.collider2
                    } else {
                        pair.collider1
                    };
                    if self
                        .fighters
                        .iter()
                        .any(|f| f.beast.body.ball_collider == other)
                    {
                        continue;
                    }
                    damage[slot] += (impulse - d.world_floor_n_s).max(0.)
                        * d.world_per_n_s
                        * self.region_multiplier(part);
                }
                continue;
            };
            if a.0 == b.0 {
                continue;
            }
            for ((attacker, limb), (defender, region), first) in [(a, b, true), (b, a, false)] {
                if self.fighters[defender].vitals.phase != Consciousness::Active {
                    continue;
                }
                let f = &self.fighters[attacker];
                let hand = punching_hand(limb).filter(|&h| f.hands[h as usize].striking());
                let (source, attack_id, power) = if let Some(hand) = hand {
                    let action = &f.hands[hand as usize];
                    (
                        StrikeSource::Punch(hand),
                        action.attack_id,
                        action.power * 1.45,
                    )
                } else if let Some(m) = f.active_move.filter(|m| m.accepts(limb)) {
                    (m.source, m.id, m.power())
                } else {
                    damage[defender] += (impulse - d.bump_floor_n_s).max(0.)
                        * d.bump_per_n_s
                        * self.region_multiplier(region);
                    continue;
                };
                let channel = source.hand().map_or(2, |h| h as usize);
                if f.last_hit[channel][defender] == attack_id {
                    continue;
                }
                let striker = motion[attacker][limb.index()];
                let target = motion[defender][region.index()];
                let mut speed = 0.0_f32;
                for m in &pair.manifolds {
                    for p in m.points.iter().filter(|p| p.data.impulse > 0.) {
                        // The solver removes much of the approach velocity on contact.
                        // Reconstruct it in the two bodies' pre-step local frames.
                        let (u, v, n) = if first {
                            (p.local_p1, p.local_p2, m.data.normal)
                        } else {
                            (p.local_p2, p.local_p1, -m.data.normal)
                        };
                        speed = speed
                            .max((striker.point_velocity(u) - target.point_velocity(v)).dot(&n));
                    }
                }
                if speed < d.minimum_closing_m_s {
                    continue;
                }
                let dealt = (impulse - d.strike_floor_n_s).max(0.)
                    * d.strike_per_n_s
                    * power
                    * self.region_multiplier(region);
                if dealt <= 0. {
                    continue;
                }
                let reduced = striker.mass * target.mass / (striker.mass + target.mass);
                let to = self.fighters[defender].beast.position(&self.world, region);
                let from = f.beast.position(&self.world, BodyPart::Chest);
                let hit = StrikeHit {
                    tick: self.tick,
                    attacker: FighterId::ALL[attacker],
                    defender: FighterId::ALL[defender],
                    source,
                    attack_id,
                    region,
                    closing_speed: speed,
                    energy_j: 0.5 * reduced * speed * speed,
                    damage: dealt,
                    direction: (to - from).xz_unit(),
                    force_scale: power,
                };
                // A fist and forearm can both touch in a single tick. Select the
                // largest hit before debiting health so replay and damage agree.
                if let Some(old) = self
                    .hits
                    .iter_mut()
                    .find(|h| h.attack_id == hit.attack_id && h.defender == hit.defender)
                {
                    if hit.damage > old.damage {
                        *old = hit;
                    }
                } else {
                    self.hits.push(hit);
                }
            }
        }
        for hit in &self.hits {
            let target = hit.defender as usize;
            let hand = hit.source.hand().map_or(2, |h| h as usize);
            self.fighters[hit.attacker as usize].last_hit[hand][target] = hit.attack_id;
            damage[target] += hit.damage;
            // The rolling stabilizer otherwise drives the hips back under a
            // stationary pivot. Carry a contact-dependent share into the whole
            // body, including that pivot. Only a solved closing hit gets a shove.
            let scale = match hit.source {
                StrikeSource::Headbutt => 3.75,
                StrikeSource::Punch(_) => 2.6,
                _ => continue,
            };
            let speed = scale * hit.force_scale.min(1.) * (hit.closing_speed / 3.5).clamp(0.90, 1.);
            let body = &self.fighters[target].beast.body;
            let direction = self.fighters[hit.attacker as usize].beast.forward();
            for &part in body.parts.iter().chain([&body.ball]) {
                let rb = &mut self.world.bodies[part];
                rb.apply_impulse(direction * rb.mass() * speed, true);
            }
        }
        damage
    }
}

trait FlatUnit {
    fn xz_unit(self) -> [f32; 3];
}

impl FlatUnit for rapier3d::prelude::Vector<f32> {
    fn xz_unit(self) -> [f32; 3] {
        let n = (self.x * self.x + self.z * self.z).sqrt();
        if n < 1e-6 {
            [0.0, 0.0, 0.0]
        } else {
            [self.x / n, 0.0, self.z / n]
        }
    }
}
