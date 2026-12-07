use super::Duel;
use crate::{BodyPart, Consciousness, StrikeSource};
use rapier3d::prelude::*;

impl Duel {
    pub(super) fn drive_dropkicks(&mut self) {
        for &id in self.fighter_ids() {
            let i = id as usize;
            let fighter = &self.fighters[i];
            let Some(rules) = fighter.kick.drop_rules() else {
                continue;
            };
            self.poise[i].tumble = self.poise[i].tumble.max(2);
            if !fighter.kick.launching() {
                continue;
            }
            let chest = &self.world.bodies[fighter.bodies[BodyPart::Chest.index()]];
            let direction = chest.rotation() * -Vector::z();
            let Some(forward) = vector![direction.x, 0., direction.z].try_normalize(1e-4) else {
                continue;
            };
            // One bounded push preserves the run-up. Rotating around the center of
            // mass brings both feet forward without giving the jump extra height.
            let mut center = Vector::zeros();
            let mut mass = 0.;
            for handle in fighter.bodies {
                let body = &self.world.bodies[handle];
                center += body.center_of_mass().coords * body.mass();
                mass += body.mass();
            }
            center /= mass;
            let spin = forward.cross(&Vector::y()) * rules.lean_rad_s;
            for handle in fighter.bodies {
                let body = &mut self.world.bodies[handle];
                let change = forward * rules.forward_boost_m_s
                    + spin.cross(&(body.center_of_mass().coords - center));
                body.set_linvel(*body.linvel() + change, true);
                body.set_angvel(*body.angvel() + spin, true);
            }
        }
    }

    pub(super) fn settle_dropkicks(&mut self) {
        for &id in self.fighter_ids() {
            let i = id as usize;
            let fighter = &self.fighters[i];
            let Some(rules) = fighter.kick.drop_rules() else {
                continue;
            };
            let hit = self.hits.iter().any(|h| {
                h.attacker == id
                    && h.source == StrikeSource::Dropkick
                    && self.vitals[h.defender as usize].phase == Consciousness::Active
            });
            let mut impulse = 0.;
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
                    impulse += pair.total_impulse_magnitude();
                }
            }
            // A large surface impulse can end a dive against a wall as well as
            // the floor. Quiet foot support also ends a gentle landing.
            let landed = !fighter.kick.launching()
                && (impulse >= rules.landing_impulse_n_s
                    || (!fighter.walking.jumping() && fighter.walking.state.feet.contains(&true)));
            if self.fighters[i].kick.land_or_hit(landed, impulse, hit) {
                self.poise[i].tumble = u16::from(rules.recovery_ticks);
            }
        }
    }
}
