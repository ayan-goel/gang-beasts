//! The carrier pulls a raised opponent back over the shoulders. A deliberate
//! release converts this motion into one impulse, regardless of hand order.
use super::*;

#[derive(Default, Clone, Copy)]
pub(super) struct Carry {
    target: Option<FighterId>,
    ticks: u16,
    both: bool,
}

impl Carry {
    pub fn windup(self) -> f32 {
        // The lift-to-release interval in the throw demonstration is about
        // 0.4 seconds. A short hold gives a lighter toss than a full carry.
        (f32::from(self.ticks) / 24.).min(1.)
    }
}

impl Duel {
    pub(super) fn prepare_throw(&mut self, slot: usize) {
        let id = FighterId::ALL[slot];
        let [left, right] = [Hand::Left, Hand::Right].map(|h| self.grip(id, h).map(|g| g.target));
        let f = &mut self.fighters[slot];
        let Some(target) = left.or(right).filter(|_| f.lift && !f.beast.stoop) else {
            f.carry = Carry::default();
            return;
        };
        if f.carry.target != Some(target) {
            f.carry = Carry {
                target: Some(target),
                ..Default::default()
            };
        }
        f.carry.both |= left == right;
        f.carry.ticks = f.carry.ticks.saturating_add(1);
    }

    pub(super) fn throw_if_ready(&mut self, id: FighterId, target: FighterId) {
        let slot = id as usize;
        let owner = &self.fighters[slot];
        let load = &self.fighters[target as usize];
        let carry = owner.carry;
        let speed = owner.beast.velocity(&self.world);
        let arms = owner.beast.forward();
        if !owner.lift
            || carry.target != Some(target)
            || carry.ticks < 6
            || owner.vitals.phase != Consciousness::Active
            || !owner.beast.is_upright()
            || load.eliminated
        {
            return;
        }
        let height = load.beast.center_of_mass(&self.world).y
            - owner.beast.position(&self.world, BodyPart::Pelvis).y;
        if height < 0.38 {
            return;
        }
        // Preserve the swing and run-up, limiting both so a violent collision
        // at release cannot multiply itself into an unbounded launch.
        let motion = load.beast.velocity(&self.world);
        let forward = speed.dot(&arms).clamp(0., 3.6);
        let swing = (motion - arms * motion.dot(&arms)).xz().cap_magnitude(2.5);
        let power = carry.windup() * if carry.both { 1. } else { 0.63 };
        let launch = arms * (2.4 + power * 3.8 + forward * 0.95)
            + vector![
                swing.x,
                1.6 + power * 2.4 + motion.y.clamp(0., 2.) * 0.35,
                swing.y
            ];
        let impulse = (launch - motion).cap_magnitude(11.);
        // Share the velocity change across the actual mass. Applying all of
        // it to a gripped ankle spins the leg while the hips barely move.
        let body = &load.beast.body;
        for &part in body.parts.iter().chain([&body.ball]) {
            let rb = &mut self.world.bodies[part];
            rb.apply_impulse(impulse * rb.mass(), true);
        }
        let recoil = if owner.beast.grounded { 0.14 } else { 1. };
        for &part in owner
            .beast
            .body
            .parts
            .iter()
            .chain([&owner.beast.body.ball])
        {
            let rb = &mut self.world.bodies[part];
            rb.apply_impulse(-impulse * rb.mass() * recoil, true);
        }
        for hand in [Hand::Left, Hand::Right] {
            if self.grip(id, hand).is_some_and(|g| g.target == target) {
                self.grips.release(&mut self.world, id, hand);
                self.fighters[slot].hands[hand as usize].clear();
            }
        }
        self.fighters[slot].carry = Carry::default();
    }
}
