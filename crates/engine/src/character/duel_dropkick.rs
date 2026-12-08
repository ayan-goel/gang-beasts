use super::{Duel, FighterId};
use crate::{BodyPart, Consciousness, StrikeSource};
use rapier3d::prelude::*;

impl Duel {
    pub(super) fn drive_dropkicks(&mut self) {
        for &id in self.fighter_ids() {
            let i = id as usize;
            let fighter = &mut self.fighters[i];
            let Some(rules) = fighter.kick.drop_rules() else {
                continue;
            };
            self.poise[i].tumble = self.poise[i].tumble.max(2);
            if !fighter.kick.launching() {
                if let Some(boost) = fighter.kick.take_acceleration() {
                    for handle in fighter.bodies {
                        let body = &mut self.world.bodies[handle];
                        body.set_linvel(*body.linvel() + boost, true);
                    }
                }
                continue;
            }
            let chest = &self.world.bodies[fighter.bodies[BodyPart::Chest.index()]];
            let running = fighter.kick.running_dive();
            let direction = if running {
                fighter.walking.movement_intent()
            } else {
                chest.rotation() * -Vector::z()
            };
            let Some(forward) = vector![direction.x, 0., direction.z].try_normalize(1e-4) else {
                continue;
            };
            fighter
                .kick
                .set_launch_heading(forward, fighter.walking.movement_intent());
            // The running lunge leaves the deck under its own power. A kick from
            // an existing jump keeps its vertical velocity.
            if fighter.kick.flipping() {
                self.pitch_in_air(
                    id,
                    forward.cross(&Vector::y()) * rules.flip_pitch_rad_s,
                    Vector::zeros(),
                );
                continue;
            }
            let boost = if running {
                forward * rules.running_boost_m_s + Vector::y() * rules.running_lift_m_s
            } else {
                forward * rules.forward_boost_m_s
            };
            self.pitch_in_air(id, forward.cross(&Vector::y()) * rules.lean_rad_s, boost);
        }
    }

    /// Rotate the jointed body about its common mass center, preserving the takeoff momentum.
    pub(super) fn pitch_in_air(
        &mut self,
        id: crate::FighterId,
        spin: Vector<Real>,
        boost: Vector<Real>,
    ) {
        let mut center = Vector::zeros();
        let mut mass = 0.;
        for handle in self.fighters[id as usize].bodies {
            let body = &self.world.bodies[handle];
            center += body.center_of_mass().coords * body.mass();
            mass += body.mass();
        }
        center /= mass;
        for handle in self.fighters[id as usize].bodies {
            let body = &mut self.world.bodies[handle];
            let change = boost + spin.cross(&(body.center_of_mass().coords - center));
            body.set_linvel(*body.linvel() + change, true);
            body.set_angvel(*body.angvel() + spin, true);
        }
    }

    pub(super) fn settle_aerial_strikes(&mut self) -> [f32; FighterId::ALL.len()] {
        let mut self_damage = [0.; FighterId::ALL.len()];
        for &id in self.fighter_ids() {
            let i = id as usize;
            let fighter = &self.fighters[i];
            let kick = fighter.kick.drop_rules();
            let diving = fighter.headbutt.diving();
            if kick.is_none() && !diving {
                continue;
            }
            let mut impulse = 0.;
            let mut head_impulse = 0.;
            let mut floor_contact = false;
            for body in fighter.bodies {
                let handle = self.world.bodies[body].colliders()[0];
                for pair in self
                    .world
                    .narrow_phase
                    .contact_pairs_with(handle)
                    .filter(|p| p.has_any_active_contact)
                {
                    let other = if pair.collider1 == handle {
                        pair.collider2
                    } else {
                        pair.collider1
                    };
                    if self.world.colliders[other]
                        .parent()
                        .is_some_and(|h| self.fighters.iter().any(|f| f.bodies.contains(&h)))
                    {
                        continue;
                    }
                    let load = pair.total_impulse_magnitude();
                    floor_contact |= pair.manifolds.iter().any(|m| {
                        let up = if pair.collider1 == handle {
                            -m.data.normal.y
                        } else {
                            m.data.normal.y
                        };
                        up >= 0.7 && m.points.iter().any(|p| p.data.impulse > 0.)
                    });
                    impulse += load;
                    if body == fighter.bodies[BodyPart::Head.index()] {
                        head_impulse += load;
                    }
                }
            }
            // A large surface impulse can end a dive against a wall as well as
            // the floor. Quiet foot support also ends a gentle landing.
            let supported =
                !fighter.walking.jumping() && fighter.walking.state.feet.contains(&true);
            if diving {
                let hit = self.hits.iter().any(|h| {
                    h.attacker == id
                        && matches!(h.source, StrikeSource::Headbutt | StrikeSource::BellyFlop)
                });
                if hit || supported || impulse >= fighter.headbutt.landing_impulse() {
                    self_damage[i] += self.fighters[i].headbutt.finish_dive(hit, head_impulse);
                }
            }
            let Some(rules) = kick else { continue };
            let hit = self.hits.iter().any(|h| {
                h.attacker == id
                    && h.source == StrikeSource::Dropkick
                    && self.vitals[h.defender as usize].phase == Consciousness::Active
            });
            let landed = !self.fighters[i].kick.launching()
                && (impulse >= rules.landing_impulse_n_s || supported);
            if landed
                && floor_contact
                && let Some(boost) = self.fighters[i].kick.start_landing_slide()
            {
                for h in self.fighters[i].bodies {
                    let body = &mut self.world.bodies[h];
                    body.set_linvel(*body.linvel() + boost, true);
                }
                continue;
            }
            if let Some(cost) = self.fighters[i].kick.land_or_hit(landed, impulse, hit) {
                self_damage[i] += cost;
                self.poise[i].tumble = u16::from(rules.recovery_ticks);
            }
        }
        self_damage
    }
}
