use super::{Duel, FighterId};
use crate::{Consciousness, Vitals};

impl Duel {
    pub fn vitals(&self, id: FighterId) -> Vitals {
        self.vitals[id as usize]
    }
    pub fn consciousness_changes(&self) -> &[(FighterId, Consciousness)] {
        &self.changes
    }

    pub(super) fn resolve_health(&mut self) {
        // All attackers complete contact resolution before anyone can lose control.
        self.hits
            .retain(|hit| self.vitals[hit.defender as usize].phase == Consciousness::Active);
        let mut damage = [0.; FighterId::ALL.len()];
        for hit in &mut self.hits {
            let defender = hit.defender as usize;
            damage[defender] += hit.damage;
            // The hit readout reports the health cost. The physical impact still uses its full momentum.
            hit.damage =
                self.vitals[defender].effective_damage(self.tick, hit.damage, &self.health_rules);
        }
        for &id in self.fighter_ids() {
            let i = id as usize;
            damage[i] += std::mem::take(&mut self.fighters[i].kick.miss_damage);
            if let Some(next) = self.vitals[i].advance(self.tick, damage[i], &self.health_rules) {
                if next == Consciousness::KnockedOut {
                    self.release_hands(id);
                    self.fighters[i].hands.clear();
                    self.fighters[i].kick.cancel();
                    self.fighters[i].headbutt.cancel();
                    self.fighters[i].walking.reset();
                    self.lifting[i] = false;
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
