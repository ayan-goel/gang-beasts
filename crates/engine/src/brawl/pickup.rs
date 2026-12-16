//! Hands seek nearby low surfaces independently. The grip solver still requires
//! real contact and checks intervening solids before installing either joint.
use super::*;

impl Duel {
    pub(super) fn floor_targets(&self, slot: usize) -> [Option<Point<Real>>; 2] {
        let f = &self.fighters[slot];
        let owner = FighterId::ALL[slot];
        // Lift is often pressed together with both hands. Give any free
        // palm one approach before switching from the floor to overhead.
        let seeking = [Hand::Left, Hand::Right]
            .into_iter()
            .any(|hand| !self.grips.attached(owner, hand) && f.hands[hand as usize].approaching());
        if (f.lift && !seeking)
            || f.jump
            || (!f.beast.grounded && !f.beast.stoop)
            || !f.beast.is_upright()
            || !f
                .hands
                .iter()
                .any(|a| matches!(a.phase, HandPhase::Reach | HandPhase::Gripping))
            || [Hand::Left, Hand::Right]
                .iter()
                .any(|&h| self.arena_grip(owner, h).is_some())
        {
            return [None; 2];
        }
        let hip = f.beast.position(&self.world, BodyPart::Pelvis);
        let forward = f.beast.forward();
        let tuning = self.lift_tuning.stoop;
        let mut targets = [None; 2];
        let mut best = f32::INFINITY;
        for (index, other) in self.fighters.iter().enumerate() {
            if slot == index || other.eliminated {
                continue;
            }
            let torso = other.beast.position(&self.world, BodyPart::Chest);
            if torso.y > hip.y + 0.15 && other.beast.is_upright() {
                continue;
            }
            // A prone opponent can point either way. Measure to the nearest
            // body part, since an ankle can be much closer than the pelvis.
            let mut pair = [None; 2];
            let mut costs = [f32::INFINITY; 2];
            for part in BodyPart::ALL {
                let point = other.beast.position(&self.world, part);
                let delta = point - hip;
                let depth = forward.dot(&delta);
                if depth < 0.01
                    || depth < delta.xz().norm() * 0.28
                    || delta.xz().norm() > tuning.range_m
                    || delta.y > 0.10
                {
                    continue;
                }
                for (i, side) in [-1., 1.].into_iter().enumerate() {
                    let offset = Vector::y().cross(&forward) * (-0.18 * side);
                    let cost = (delta - offset).xz().norm_squared() - 0.28 * delta.y;
                    if cost < costs[i] {
                        costs[i] = cost;
                        pair[i] = Some(point);
                    }
                }
            }
            let score = costs[0] + costs[1];
            if score < best {
                best = score;
                targets = pair;
            }
        }
        targets
    }
}
