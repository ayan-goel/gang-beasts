use super::Duel;
use crate::BodyPart;
use crate::StrikeSource;
use rapier3d::prelude::*;

impl Duel {
    /// Knock back and unsettle each fighter struck this tick.
    ///
    /// Contact alone barely moved a 40 kg rig: a fist of about 1.5 kg at 4 m/s
    /// carries 6 N·s. Each accepted hit now adds a bounded knockback impulse along
    /// the attacker's heading, scaled by the hit's angle and speed multiplier,
    /// and briefly weakens the defender's upright assist so the hit reads as a
    /// stagger. Part of the impulse is on head and chest only, rocking the trunk
    /// back; whether that ends in a fall depends on posture, support and what
    /// else lands, not on a scripted animation. Applied after the solve, so it
    /// acts on the next tick like any other impulse.
    pub(super) fn react_to_hits(&mut self) {
        let r = self.combat.reactions;
        for hit in &self.hits {
            let (knockback, stagger) = match hit.source {
                // A punch whose button is still held is a grab attempt: shoving the
                // target away would defeat the grab that follows, so it lands its
                // damage and stagger without knockback.
                StrikeSource::Punch(hand)
                    if self.fighters[hit.attacker as usize].hands.held(hand) =>
                {
                    (0., r.punch_stagger)
                }
                StrikeSource::Punch(_) => (r.punch_knockback_n_s, r.punch_stagger),
                StrikeSource::BellyFlop => (r.belly_flop_knockback_n_s, r.headbutt_stagger),
                StrikeSource::Kick => (0.7 * r.punch_knockback_n_s, 0.7 * r.punch_stagger),
                StrikeSource::Headbutt | StrikeSource::Dropkick => {
                    (r.headbutt_knockback_n_s, r.headbutt_stagger)
                }
            };
            let push = Vector::from(hit.direction);
            let impulse = (push * (1. - r.lift_fraction) + Vector::y() * r.lift_fraction)
                * knockback
                * hit.force_scale;
            let bodies = self.fighters[hit.defender as usize].bodies;
            let mass = |parts: &[RigidBodyHandle]| -> f32 {
                parts.iter().map(|&b| self.world.bodies[b].mass()).sum()
            };
            let whole = mass(&bodies);
            let upper = [
                bodies[BodyPart::Head.index()],
                bodies[BodyPart::Chest.index()],
            ];
            let top = mass(&upper);
            // Mass-proportional shares give every body the same velocity change,
            // so the rig moves as a unit without straining its joints.
            for &body in &bodies {
                let m = self.world.bodies[body].mass();
                let mut share = impulse * (1. - r.upper_body_share) * m / whole;
                if upper.contains(&body) {
                    share += impulse * r.upper_body_share * m / top;
                }
                self.world.bodies[body].apply_impulse(share, true);
            }
            // Whiplash: snap head and chest back along the blow, about the
            // horizontal axis across it. Motors bring them back, so the hit
            // reads as a jerk rather than a slow lean.
            let [head_whip, chest_whip] = match hit.source {
                StrikeSource::Punch(_) => r.punch_whip_rad_s,
                StrikeSource::Kick => r.punch_whip_rad_s.map(|v| v * 0.7),
                StrikeSource::Headbutt | StrikeSource::Dropkick | StrikeSource::BellyFlop => {
                    r.headbutt_whip_rad_s
                }
            };
            let axis = Vector::y().cross(&push);
            let scale = hit.force_scale.min(1.5);
            for (part, whip) in [(BodyPart::Head, head_whip), (BodyPart::Chest, chest_whip)] {
                let body = &mut self.world.bodies[bodies[part.index()]];
                let spin = *body.angvel() + axis * whip * scale;
                body.set_angvel(spin, true);
            }
            let poise = &mut self.poise[hit.defender as usize];
            let remaining = if poise.stagger_total == 0 {
                0.
            } else {
                poise.stagger * f32::from(poise.stagger_left) / f32::from(poise.stagger_total)
            };
            poise.stagger = remaining.max(stagger * hit.force_scale.min(1.));
            poise.stagger_left = r.stagger_ticks;
            poise.stagger_total = r.stagger_ticks;
            poise.steady = r.steady_ticks;
        }
    }
}

impl Duel {
    /// Decide how each fighter knocked down this tick leaves its feet.
    ///
    /// Gang Beasts footage shows both outcomes: a hard blow launches the body,
    /// while a fighter worn down by lighter hits folds in place. The deciding
    /// blow is the heaviest hit on that fighter this tick. Runs after
    /// `react_to_hits`, so a launch replaces the ordinary knockback.
    pub(super) fn knockdown_outcomes(&mut self) {
        let k = self.combat.knockdown;
        let downed: Vec<_> = self
            .changes
            .iter()
            .filter(|(_, phase)| *phase == crate::Consciousness::KnockedOut)
            .map(|(id, _)| *id)
            .collect();
        for id in downed {
            let Some(blow) = self
                .hits
                .iter()
                .filter(|h| h.defender == id)
                .max_by(|a, b| a.damage.total_cmp(&b.damage))
                .copied()
            else {
                continue;
            };
            let bodies = self.fighters[id as usize].bodies;
            let push = Vector::from(blow.direction);
            if blow.damage >= k.launch_damage {
                let t = ((blow.damage - k.launch_damage)
                    / (k.launch_full_damage - k.launch_damage))
                    .clamp(0., 1.);
                let [slow, fast] = k.launch_speed_m_s;
                let speed = slow + (fast - slow) * t;
                let change = push * speed * (1. - k.launch_up_fraction)
                    + Vector::y() * speed * k.launch_up_fraction;
                let tumble = Vector::y().cross(&push) * k.launch_spin_rad_s * (0.5 + 0.5 * t);
                for &body in &bodies {
                    let body = &mut self.world.bodies[body];
                    body.set_linvel(*body.linvel() + change, true);
                    body.set_angvel(*body.angvel() + tumble, true);
                }
            } else {
                // Fold where it stands: shed most horizontal motion so the
                // crumple tuck drops the body in a heap at the spot it was hit.
                for &body in &bodies {
                    let body = &mut self.world.bodies[body];
                    let v = *body.linvel();
                    let keep = vector![v.x * k.crumple_keep, v.y.min(0.), v.z * k.crumple_keep];
                    body.set_linvel(keep, true);
                }
            }
        }
    }

    /// Throw `target` if `owner` just let go of its last hold while lifting it
    /// clear of the owner's hips. A single release of one hand while the other
    /// still holds is not a throw, so the bonus applies once per throw.
    pub(super) fn throw_if_released(
        &mut self,
        owner: super::FighterId,
        hand: crate::Hand,
        grip: crate::GripState,
    ) {
        let target = grip.target;
        let still_holding = [crate::Hand::Left, crate::Hand::Right]
            .into_iter()
            .any(|h| {
                self.grips
                    .state(owner, h)
                    .is_some_and(|g| g.target == target)
            });
        // A target clinging to the thrower is hanging on, not airborne: letting
        // go of it is a release, not a throw.
        let clinging = [crate::Hand::Left, crate::Hand::Right]
            .into_iter()
            .any(|h| {
                self.grips
                    .state(target, h)
                    .is_some_and(|g| g.target == owner)
            });
        if still_holding || !self.lifting[owner as usize] {
            return;
        }
        let rules = self.combat.throw;
        let pelvis = |id: super::FighterId| {
            *self.world.bodies[self.fighters[id as usize].bodies[BodyPart::Pelvis.index()]]
                .translation()
        };
        if pelvis(target).y < pelvis(owner).y + rules.minimum_lift_m {
            return;
        }
        let chest =
            &self.world.bodies[self.fighters[owner as usize].bodies[BodyPart::Chest.index()]];
        let facing = chest.rotation() * -Vector::z();
        let fighter = &self.fighters[owner as usize];
        let palm = &self.world.bodies[fighter.bodies[hand.body().index()]];
        let release_point = palm.position() * Point::from(grip.hand_anchor);
        // A moving deck already carries both bodies. Only the swing relative to that
        // support should steer the release assist, or a stationary lift will throw sideways.
        let motion = palm.velocity_at_point(&release_point)
            - Vector::from(fighter.walking.state.support_velocity);
        let swing = vector![motion.x, 0., motion.z];
        let swing_direction = swing.try_normalize(1e-3);
        let Some(forward) = vector![facing.x, 0., facing.z]
            .try_normalize(1e-3)
            .or(swing_direction)
        else {
            return;
        };
        // The wrists can swing back toward the chest during a stationary overhead lift.
        // Keep its forward toss unless the player is driving the carry or turn.
        let weight = if fighter.walking.has_movement_input() {
            (swing.norm() / rules.full_swing_speed_m_s).min(1.)
        } else {
            0.
        };
        // A hard, deliberate swing can wrench a resisting fighter's hands loose.
        // Deck travel and an idle arm snapping back from extension cannot fund it.
        let hard_throw =
            fighter.walking.has_movement_input() && swing.norm() > rules.superthrow_speed_m_s;
        if clinging && !hard_throw {
            return;
        }
        if hard_throw {
            for held in [crate::Hand::Left, crate::Hand::Right] {
                self.grips.break_grip(&mut self.world, target, held);
            }
        }
        let direction = forward.lerp(&swing_direction.unwrap_or(forward), weight);
        let change = direction * rules.forward_speed_m_s + Vector::y() * rules.upward_speed_m_s;
        // Mass-proportional impulses give every limb the same velocity change,
        // so the body flies as a unit instead of being torn at the joints.
        for &body in &self.fighters[target as usize].bodies {
            let mass = self.world.bodies[body].mass();
            self.world.bodies[body].apply_impulse(change * mass, true);
        }
        self.throws[target as usize].arm_impact(self.tick, false);
        self.poise[target as usize].tumble = rules.tumble_ticks;
        self.lifting[owner as usize] = false;
    }
}

#[cfg(test)]
#[path = "reaction_tests.rs"]
mod tests;
