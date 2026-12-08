use super::{Duel, FighterId};
use crate::{BodyPart, Hand, combat::WakeButton};
use rapier3d::prelude::*;

const IMPACT_PARTS: [BodyPart; 5] = [
    BodyPart::Head,
    BodyPart::Chest,
    BodyPart::Pelvis,
    BodyPart::LeftFoot,
    BodyPart::RightFoot,
];

#[derive(Default, Copy, Clone)]
pub(super) struct ThrowState {
    pub lower: bool,
    tiger_chord_held: bool,
    flip_target: Option<FighterId>,
    flip_ticks: u8,
    crossing: Option<(Vector<Real>, u8)>,
    impact_until: Option<u64>,
    incoming: [Vector<Real>; 5],
    driven_down: bool,
    was_carrying: bool,
}

impl ThrowState {
    pub fn clear_flip(&mut self) {
        self.crossing = None;
        self.flip_target = None;
        self.flip_ticks = 0;
    }

    pub fn arm_impact(&mut self, tick: u64, driven_down: bool) {
        // Only the first hard surface contact during the throw can deal slam damage.
        self.impact_until = Some(tick + 45);
        self.driven_down = driven_down;
    }
}

impl Duel {
    pub(super) fn update_tiger_stance(&mut self, owner: FighterId) {
        let i = owner as usize;
        let held = [WakeButton::Jump, WakeButton::Kick, WakeButton::Headbutt]
            .into_iter()
            .all(|button| self.vitals[i].button_held(button));
        let was_held = std::mem::replace(&mut self.throws[i].tiger_chord_held, held);
        let fighter = &mut self.fighters[i];
        if !held {
            fighter.walking.crouching_tiger = false;
        } else if !was_held
            && fighter.walking.state.feet.contains(&true)
            && !fighter.walking.jumping()
            && fighter.kick.drop_rules().is_none()
            && !fighter.headbutt.diving()
            && fighter.walking.state.recovery_strength == 0.
            && ![Hand::Left, Hand::Right]
                .into_iter()
                .any(|h| self.grips.attached(owner, h))
        {
            // Resolve the chord once after all input edges and before spending the jump.
            fighter.walking.crouching_tiger = true;
            fighter.walking.clear_jump_input();
            fighter.kick.cancel();
            fighter.headbutt.cancel();
        }
    }

    pub(super) fn drive_throws(&mut self) {
        for &owner in self.fighter_ids() {
            let i = owner as usize;
            let lower = std::mem::take(&mut self.throws[i].lower);
            if !self.accepts_input(owner) {
                self.throws[i].clear_flip();
                continue;
            }
            let grips = [Hand::Left, Hand::Right].map(|h| self.grips.state(owner, h));
            if lower && self.throws[i].was_carrying && !self.lifting[i] {
                let mut lowered = None;
                for grip in grips.into_iter().flatten() {
                    if lowered != Some(grip.target) {
                        self.lower_opponent(owner, grip.target);
                        lowered = Some(grip.target);
                    }
                }
            }
            self.throws[i].was_carrying = self.lifting[i] && grips.iter().any(Option::is_some);
            let upper_grip =
                |g: crate::GripState| matches!(g.region, BodyPart::Head | BodyPart::Chest);
            let target = match grips {
                [Some(a), Some(b)]
                    if self.lifting[i]
                        && a.target == b.target
                        && upper_grip(a)
                        && upper_grip(b) =>
                {
                    Some(a.target)
                }
                _ => None,
            };
            let Some(target) = target else {
                self.throws[i].clear_flip();
                continue;
            };
            self.drive_sunset_flip(owner, target);
        }
    }

    fn lower_opponent(&mut self, owner: FighterId, target: FighterId) {
        let hip = |id: FighterId| {
            &self.world.bodies[self.fighters[id as usize].bodies[BodyPart::Pelvis.index()]]
        };
        if hip(target).translation().y
            < hip(owner).translation().y + self.combat.throw.minimum_lift_m
        {
            return;
        }
        // Drive the retained handles down. Releasing both hands in the same input
        // frame leaves no handle, so it cannot strike an opponent already let go.
        let handles = self.fighters[target as usize].bodies;
        let mass: f32 = handles.iter().map(|h| self.world.bodies[*h].mass()).sum();
        let speed = (-5. - hip(target).linvel().y).clamp(-6., 0.);
        let impulse = Vector::y() * speed * mass;
        let holding: Vec<_> = [Hand::Left, Hand::Right]
            .into_iter()
            .filter_map(|hand| self.grips.state(owner, hand).filter(|g| g.target == target))
            .collect();
        // The arms rotate the seized limb while the rest of the payload follows down.
        // Spreading most of the drive avoids a large single-joint solver correction.
        for h in handles {
            let body = &mut self.world.bodies[h];
            body.apply_impulse(Vector::y() * speed * body.mass() * 0.8, true);
        }
        for grip in &holding {
            let body = &mut self.world.bodies[handles[grip.region.index()]];
            let at = body.position() * Point::from(grip.target_anchor);
            body.apply_impulse_at_point(impulse * (0.2 / holding.len() as f32), at, true);
        }
        let owner_bodies = self.fighters[owner as usize].bodies;
        let owner_mass: f32 = owner_bodies
            .iter()
            .map(|h| self.world.bodies[*h].mass())
            .sum();
        for h in owner_bodies {
            let body = &mut self.world.bodies[h];
            body.apply_impulse(-impulse * (body.mass() / owner_mass), true);
        }
        self.throws[target as usize].arm_impact(self.tick, true);
    }

    fn drive_sunset_flip(&mut self, owner: FighterId, target: FighterId) {
        let i = owner as usize;
        let direction = self.fighters[i].walking.movement_intent();
        let handles = self.fighters[i].bodies;
        let holding = self.vitals[i].button_held(WakeButton::Headbutt);
        if self.throws[i].flip_target != Some(target) {
            self.throws[i].clear_flip();
            if !holding {
                return;
            }
            self.throws[i].flip_target = Some(target);
        }
        if !holding && self.throws[i].crossing.is_none() {
            let hips = self.world.bodies[handles[BodyPart::Pelvis.index()]].translation();
            let head = self.world.bodies[handles[BodyPart::Head.index()]].translation();
            let Some(forward) = direction
                .try_normalize(0.1)
                .filter(|_| self.throws[i].flip_ticks >= 9 && hips.y > head.y)
            else {
                self.throws[i].clear_flip();
                return;
            };
            self.throws[i].crossing = Some((forward, 0));
            self.poise[target as usize].tumble = self.combat.throw.tumble_ticks;
        }
        self.throws[i].flip_ticks = self.throws[i].flip_ticks.saturating_add(1);
        self.poise[i].tumble = self.poise[i].tumble.max(2);
        let pivot = (self.world.bodies[handles[BodyPart::LeftHand.index()]].translation()
            + self.world.bodies[handles[BodyPart::RightHand.index()]].translation())
            * 0.5;
        let chest = self.fighters[target as usize].bodies[BodyPart::Chest.index()];
        let support = *self.world.bodies[chest].linvel();
        let hip = self.world.bodies[handles[BodyPart::Pelvis.index()]].translation();
        let offset = hip - self.world.bodies[chest].translation();
        let away = vector![offset.x, 0., offset.z]
            .try_normalize(0.01)
            .unwrap_or(Vector::zeros());
        let axis = if let Some((forward, age)) = &mut self.throws[i].crossing {
            // Swing the lower body across the load before driving the feet back
            // down. The equal reaction on the held fighter supplies the lift.
            *age += 1;
            let angle = f32::from(*age) / 28. * std::f32::consts::PI;
            *forward * angle.sin() + Vector::y() * angle.cos()
        } else {
            let angle = (f32::from(self.throws[i].flip_ticks) / 24.).min(1.) * std::f32::consts::PI;
            away * angle.sin() - Vector::y() * angle.cos()
        };
        // Move the legs toward a handstand around the actual grips. Losing either
        // joint aborts the maneuver on the next tick.
        for part in [BodyPart::Pelvis, BodyPart::LeftShin, BodyPart::RightShin] {
            let body = &mut self.world.bodies[handles[part.index()]];
            let height = if part == BodyPart::Pelvis { 0.35 } else { 0.85 };
            let goal = pivot + axis * height;
            let desired = ((goal - body.translation()) * 9.).cap_magnitude(5.) + support;
            let impulse = (desired - body.linvel()).cap_magnitude(2.8) * body.mass();
            body.apply_impulse(impulse, true);
            self.world.bodies[chest].apply_impulse(-impulse, true);
        }
        if self.throws[i].crossing.is_some_and(|(_, age)| age >= 28) {
            self.throws[i].clear_flip();
        }
    }

    pub(super) fn sample_thrown_motion(&mut self) {
        for &id in self.fighter_ids() {
            let i = id as usize;
            if self.throws[i].impact_until.is_some() {
                self.throws[i].incoming = IMPACT_PARTS
                    .map(|part| *self.world.bodies[self.fighters[i].bodies[part.index()]].linvel());
            }
        }
    }

    pub(super) fn resolve_slam_impacts(&mut self, damage: &mut [f32; 8]) {
        for &id in self.fighter_ids() {
            let i = id as usize;
            let Some(until) = self.throws[i].impact_until else {
                continue;
            };
            if self.tick > until {
                self.throws[i].impact_until = None;
                continue;
            }
            let mut strongest = 0.0_f32;
            for (part, velocity) in IMPACT_PARTS.into_iter().zip(self.throws[i].incoming) {
                let foot = matches!(part, BodyPart::LeftFoot | BodyPart::RightFoot);
                if foot && !self.throws[i].driven_down {
                    continue;
                }
                let body = &self.world.bodies[self.fighters[i].bodies[part.index()]];
                let collider = body.colliders()[0];
                for pair in self
                    .world
                    .narrow_phase
                    .contact_pairs_with(collider)
                    .filter(|p| p.has_any_active_contact)
                {
                    let first = pair.collider1 == collider;
                    let other = if first {
                        pair.collider2
                    } else {
                        pair.collider1
                    };
                    let parent = self.world.colliders[other].parent();
                    if parent.is_some_and(|h| self.fighters.iter().any(|f| f.bodies.contains(&h))) {
                        continue;
                    }
                    for manifold in &pair.manifolds {
                        let normal = if first {
                            manifold.data.normal
                        } else {
                            -manifold.data.normal
                        };
                        let surface = parent.map_or(Vector::zeros(), |h| {
                            self.world.bodies[h].velocity_at_point(body.center_of_mass())
                        });
                        let closing = (velocity - surface).dot(&normal);
                        let impulse: f32 = manifold.points.iter().map(|p| p.data.impulse).sum();
                        if closing > 2.5 && impulse > 8. {
                            let scale = if foot { 0.22 } else { 0.65 };
                            strongest = strongest.max(((closing - 2.) * impulse * scale).min(65.));
                        }
                    }
                }
            }
            if strongest > 0. {
                damage[i] += strongest;
                self.throws[i].impact_until = None;
            }
        }
    }
}
