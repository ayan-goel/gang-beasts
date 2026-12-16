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
                    || delta.xz().norm() > tuning.range_m + 0.18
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

impl Duel {
    pub(super) fn standing_reach(&self, slot: usize) -> ([Option<Point<Real>>; 2], Vector<Real>) {
        let f = &self.fighters[slot];
        let owner = FighterId::ALL[slot];
        let hands = [Hand::Left, Hand::Right];
        let free =
            hands.map(|h| f.hands[h as usize].approaching() && !self.grips.attached(owner, h));
        if !free.contains(&true)
            || f.jump
            || !f.beast.grounded
            || !f.beast.is_upright()
            || hands.iter().any(|&h| self.arena_grip(owner, h).is_some())
        {
            return ([None; 2], Vector::zeros());
        }
        let chest = f.beast.position(&self.world, BodyPart::Chest);
        let facing = f.beast.forward();
        let held = hands
            .into_iter()
            .find_map(|h| self.grip(owner, h).map(|g| g.target as usize));
        // Keep both palms on one rival in a crowd. The first contact decides
        // which fighter the free hand follows during a two-handed pickup.
        let nearest = self
            .fighters
            .iter()
            .enumerate()
            .filter_map(|(i, other)| {
                if i == slot
                    || other.eliminated
                    || !other.beast.is_upright()
                    || held.is_some_and(|h| h != i)
                {
                    return None;
                }
                let to = other.beast.position(&self.world, BodyPart::Chest) - chest;
                let dist = to.xz().norm();
                if to.y.abs() > 0.55 || dist > 1.22 || facing.dot(&to) < 0.40 * dist {
                    return None;
                }
                Some((dist, other, to))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((dist, other, to)) = nearest else {
            return ([None; 2], Vector::zeros());
        };
        let toward = vector![to.x, 0., to.z]
            .try_normalize(1e-4)
            .unwrap_or(facing);
        let targets = hands.map(|h| {
            if !free[h as usize] || (!f.lift && dist < 0.77 && to.dot(&facing) > 0.8 * dist) {
                return None;
            }
            let shoulder = chest
                + Vector::y() * 0.18
                + facing.cross(&Vector::y()) * (if h == Hand::Left { -0.24 } else { 0.24 });
            [
                BodyPart::LeftUpperArm,
                BodyPart::RightUpperArm,
                BodyPart::Chest,
                BodyPart::LeftForearm,
                BodyPart::RightForearm,
            ]
            .map(|part| other.beast.position(&self.world, part))
            .into_iter()
            .min_by(|a, b| {
                (a - shoulder)
                    .norm_squared()
                    .total_cmp(&(b - shoulder).norm_squared())
            })
        });
        let approach = toward * ((dist - 0.67) * 2.).clamp(0., 0.60);
        (targets, approach)
    }
}
