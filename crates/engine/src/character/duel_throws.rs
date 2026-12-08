use super::{Duel, FighterId};
use crate::{BodyPart, Hand};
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
    impact_until: Option<u64>,
    incoming: [Vector<Real>; 5],
    driven_down: bool,
    was_carrying: bool,
}

impl ThrowState {
    pub fn arm_impact(&mut self, tick: u64, driven_down: bool) {
        // Only the first hard surface contact during the throw can deal slam damage.
        self.impact_until = Some(tick + 45);
        self.driven_down = driven_down;
    }
}

impl Duel {
    pub(super) fn drive_throws(&mut self) {
        for &owner in self.fighter_ids() {
            let i = owner as usize;
            let lower = std::mem::take(&mut self.throws[i].lower);
            if !self.accepts_input(owner) {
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
