use super::{Duel, FighterId};
use crate::BodyPart;
use crate::{Consciousness, Hand, TICK_SECONDS};
use rapier3d::prelude::*;

/// Per-fighter upright-assist state.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Poise {
    /// Ticks since either foot last had valid support.
    airborne: u16,
    /// Remaining ticks with no upright assist, set by throws and hard hits.
    pub tumble: u16,
    /// Fraction of upright assist removed by a recent hit, fading over `stagger_ticks`.
    pub stagger: f32,
    pub stagger_left: u16,
    pub stagger_total: u16,
    /// Ticks after a hit during which an idle, tipped fighter re-engages its
    /// stronger leg motors to stand back up.
    pub steady: u16,
    /// Pelvis and chest assist latches, set past `engage_up_y` and cleared
    /// above `release_up_y`.
    latched: [bool; 2],
}

impl Poise {
    fn strength(&self, supported: bool, jumping: bool, grace: u16, airborne_fraction: f32) -> f32 {
        if self.tumble > 0 {
            return 0.;
        }
        // Only an intentional jump keeps partial assist in the air. Walking off a
        // ledge, a collapsing floor or a throw must tumble and reach as before.
        let base = if supported {
            1.
        } else if jumping && self.airborne <= grace {
            airborne_fraction
        } else {
            0.
        };
        let fade = if self.stagger_total == 0 {
            0.
        } else {
            self.stagger * f32::from(self.stagger_left) / f32::from(self.stagger_total)
        };
        base * (1. - fade)
    }
}

impl Duel {
    /// Upright assist for conscious fighters.
    ///
    /// The bounded pelvis tilt motor (30 N·m) cannot hold a 40 kg rig past about
    /// 10 degrees, so ordinary walking, turning and punching toppled fighters with
    /// no hit involved. This adds a world-referenced tilt torque on the pelvis and
    /// chest, the same family of assist active-ragdoll brawlers use, while keeping
    /// every way a fighter is meant to fall:
    /// - zero while knocked out, during get-up recovery, or past `minimum_up_y`,
    ///   so a fighter already going over completes the fall;
    /// - full only with foot support, reduced during an intentional jump, and
    ///   zero for any other airborne state, so throws and ledge drops still tumble;
    /// - yaw is never assisted, and hits can scale it down through stagger.
    pub(super) fn apply_poise(&mut self) {
        let rules = self.combat.poise;
        for &id in self.fighter_ids() {
            let i = id as usize;
            let poise = &mut self.poise[i];
            poise.tumble = poise.tumble.saturating_sub(1);
            poise.stagger_left = poise.stagger_left.saturating_sub(1);
            poise.steady = poise.steady.saturating_sub(1);
            let fighter = &self.fighters[i];
            // A floor that is itself dropping away, such as a detached walkway, is
            // not footing: the fighter should ride it down and reach for a lip.
            let supported = fighter.walking.state.feet.contains(&true)
                && fighter.walking.state.support_velocity[1] > rules.falling_support_m_s;
            poise.airborne = if supported {
                0
            } else {
                poise.airborne.saturating_add(1)
            };
            if self.vitals[i].phase != Consciousness::Active
                || fighter.walking.state.recovery_strength > 0.
                || fighter.kick.sliding()
                || fighter.posture.active()
                || self.pulls[i].held
                || [Hand::Left, Hand::Right]
                    .into_iter()
                    .any(|h| self.grips.lip_anchor(id, h).is_some())
            {
                continue;
            }
            // A fighter carried by someone else must not stabilize in the air.
            let carried = !supported && self.held_by_other(id);
            let strength = if carried {
                0.
            } else {
                self.poise[i].strength(
                    supported,
                    fighter.walking.jumping(),
                    rules.airborne_grace_ticks,
                    rules.airborne_fraction,
                )
            };
            if strength <= 0. {
                continue;
            }
            let recovering = self.poise[i].steady > 0;
            let carrying = self.lifting[i]
                && [Hand::Left, Hand::Right]
                    .into_iter()
                    .any(|h| self.grips.attached(id, h));
            let load = if carrying { rules.carry_multiplier } else { 1. };
            let fighter = &mut self.fighters[i];
            let mut tipping: f32 = 0.;
            // A deliberate stoop bends the chest well past the dead zone; only the
            // pelvis keeps its assist so the fighter bends rather than topples.
            let chest_cap = if fighter.hands.stoop {
                0.
            } else {
                rules.chest_cap_nm
            };
            for (slot, (part, cap)) in [
                (BodyPart::Pelvis, rules.pelvis_cap_nm),
                (BodyPart::Chest, chest_cap),
            ]
            .into_iter()
            .enumerate()
            {
                let body = &mut self.world.bodies[fighter.bodies[part.index()]];
                let up = body.rotation() * Vector::y();
                let latch = &mut self.poise[i].latched[slot];
                if up.y < rules.minimum_up_y || up.y > rules.release_up_y || !recovering {
                    *latch = false;
                }
                if up.y < rules.minimum_up_y {
                    continue;
                }
                // A dead zone leaves ordinary gait sway to the existing pose motors,
                // which already keep a small tilt stable. The assist ramps in only
                // once a body is actually tipping, so it catches falls without
                // stiffening normal movement or ledge and mantle timing.
                let mut engage = ((rules.engage_up_y - up.y)
                    / (rules.engage_up_y - rules.full_up_y))
                    .clamp(0., 1.);
                // Latch only in the window after a hit: that is where a fighter
                // came to rest leaning back. Ordinary gait sway that brushes the
                // threshold keeps the plain ramp, leaving locomotion timing as is.
                if engage > 0. && recovering {
                    *latch = true;
                }
                if *latch {
                    engage = 1.;
                }
                if engage == 0. {
                    continue;
                }
                tipping = tipping.max(engage);
                // up × Y is the tilt axis scaled by sin(tilt); it has no yaw component.
                let error = up.cross(&Vector::y());
                let spin = *body.angvel();
                let tilt_rate = spin - Vector::y() * spin.y;
                let torque = (error * rules.stiffness_nm_per_rad
                    - tilt_rate * rules.damping_nm_s_per_rad)
                    .cap_magnitude(cap * strength * load)
                    * engage;
                body.apply_torque_impulse(torque * TICK_SECONDS, true);
            }
            // A shoved fighter could also settle with straight legs tilted back,
            // ankles at their limit and feet rocked onto their heels: trunk
            // torque alone cannot lift that, since the legs hold the pelvis to
            // the feet. While a hit latch is set, tilt the legs upright as well,
            // rotating the whole body back over flat feet.
            if supported && recovering && self.poise[i].latched.contains(&true) {
                for part in [
                    BodyPart::LeftThigh,
                    BodyPart::RightThigh,
                    BodyPart::LeftShin,
                    BodyPart::RightShin,
                ] {
                    let body = &mut self.world.bodies[fighter.bodies[part.index()]];
                    let up = body.rotation() * Vector::y();
                    if up.y < rules.minimum_up_y {
                        continue;
                    }
                    let spin = *body.angvel();
                    let torque = (up.cross(&Vector::y()) * rules.stiffness_nm_per_rad
                        - (spin - Vector::y() * spin.y) * rules.damping_nm_s_per_rad)
                        .cap_magnitude(rules.leg_cap_nm * strength);
                    body.apply_torque_impulse(torque * TICK_SECONDS, true);
                }
            }
            // An idle fighter stands on the weaker standing motor preset. Knocked
            // off vertical, those legs sagged into a held 35-degree slouch the
            // trunk assist could not lift. Re-engage the locomotion preset in
            // proportion to the tip; the controller relaxes it again once the
            // trunk has settled upright.
            // Limited to the window after a hit so scripted idle stances, such as
            // waiting on a walkway that is about to drop, keep their old dynamics.
            if supported && tipping > 0. && recovering && !fighter.walking.has_movement_input() {
                let state = &mut fighter.walking.state;
                state.motor_strength = state.motor_strength.max(tipping);
            }
        }
    }

    /// Angular damping for a knocked-out or waking body only.
    ///
    /// World-frame damping takes the noodle out of a limp body's limbs so it
    /// crumples in a heap, but on a conscious fighter it also slowed get-ups and
    /// mantles enough to fail ledge rescues, so active fighters carry none.
    pub(super) fn apply_limp_damping(&mut self, id: FighterId) {
        let limp = !matches!(
            self.vitals[id as usize].phase,
            Consciousness::Active | Consciousness::Eliminated
        );
        let tone = self.combat.tone;
        for (part, &body) in BodyPart::ALL.iter().zip(&self.fighters[id as usize].bodies) {
            let trunk = matches!(part, BodyPart::Head | BodyPart::Chest | BodyPart::Pelvis);
            let damping = match (limp, trunk) {
                (false, _) => 0.,
                (true, true) => tone.trunk_angular_damping,
                (true, false) => tone.limb_angular_damping,
            };
            let body = &mut self.world.bodies[body];
            if body.angular_damping() != damping {
                body.set_angular_damping(damping);
            }
        }
    }

    pub(super) fn held_by_other(&self, target: FighterId) -> bool {
        self.fighter_ids().iter().any(|&owner| {
            owner != target
                && [Hand::Left, Hand::Right].into_iter().any(|h| {
                    self.grips
                        .state(owner, h)
                        .is_some_and(|g| g.target == target)
                })
        })
    }
}

#[cfg(test)]
#[path = "poise_tests.rs"]
pub(super) mod tests;
