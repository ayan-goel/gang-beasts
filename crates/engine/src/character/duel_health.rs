use super::{Duel, FighterId};
use crate::{Consciousness, Vitals};

impl Duel {
    pub fn vitals(&self, id: FighterId) -> Vitals {
        self.vitals[id as usize]
    }
    pub fn consciousness_changes(&self) -> &[(FighterId, Consciousness)] {
        &self.changes
    }

    pub(super) fn scale_incoming_impacts(&mut self, impacts: &mut [f32; 8]) {
        for &id in self.fighter_ids() {
            let i = id as usize;
            if impacts[i] == 0. && !self.hits.iter().any(|h| h.defender == id) {
                continue;
            }
            let hanging = [crate::Hand::Left, crate::Hand::Right]
                .into_iter()
                .any(|h| {
                    self.grips.lip_anchor(id, h).is_some()
                        || self.grips.wall_anchor(id, h).is_some()
                });
            let scale = self.fighters[i].incoming_damage_scale(&self.world, hanging);
            impacts[i] *= scale;
            for hit in self.hits.iter_mut().filter(|h| h.defender == id) {
                hit.damage *= scale;
            }
        }
    }

    pub(super) fn resolve_health(&mut self, mut damage: [f32; FighterId::ALL.len()]) {
        // All attackers complete contact resolution before anyone can lose control.
        self.hits
            .retain(|hit| self.vitals[hit.defender as usize].phase == Consciousness::Active);
        for hit in &mut self.hits {
            let defender = hit.defender as usize;
            damage[defender] += hit.damage;
            // The hit readout reports the health cost. The physical impact still uses its full momentum.
            hit.damage =
                self.vitals[defender].effective_damage(self.tick, hit.damage, &self.health_rules);
        }
        for &id in self.fighter_ids() {
            let i = id as usize;
            if let Some(next) = self.vitals[i].advance(self.tick, damage[i], &self.health_rules) {
                if next == Consciousness::KnockedOut {
                    self.release_hands(id);
                    self.fighters[i].hands.clear();
                    self.fighters[i].kick.cancel();
                    self.fighters[i].headbutt.cancel();
                    self.fighters[i].walking.reset();
                    self.lifting[i] = false;
                    self.throws[i] = Default::default();
                    self.pulls[i] = Default::default();
                    self.springs[i].clear_input();
                }
                self.changes.push((id, next));
            }
        }
    }
}

#[cfg(test)]
#[path = "duel_health_tests.rs"]
mod tests;
