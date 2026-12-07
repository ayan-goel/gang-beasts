use super::{Duel, FighterId};
use crate::{BodyPart, physics::PhysicsWorld};

#[derive(Clone, Copy, Default)]
pub(super) struct Footsteps {
    loaded: [bool; 2],
    last: Option<u64>,
}

impl Duel {
    pub fn last_footstep(&self, id: FighterId) -> Option<u64> {
        self.footsteps[id as usize].last
    }

    pub(super) fn record_footsteps(&mut self) {
        for &id in self.fighter_ids() {
            let slot = id as usize;
            let fighter = &self.fighters[slot];
            let hip = &self.world.bodies[fighter.bodies[BodyPart::Pelvis.index()]];
            let chest = &self.world.bodies[fighter.bodies[BodyPart::Chest.index()]];
            let feet = &mut self.footsteps[slot];
            if self.vitals[slot].phase != crate::Consciousness::Active
                || !fighter.walking.has_movement_input()
                || fighter.walking.state.recovery_strength > 0.
                || chest.translation().y <= hip.translation().y
                || hip.linvel().xz().norm_squared() < 0.45 * 0.45
                || self.landings[slot].is_some_and(|(tick, _)| self.tick - tick < 15)
            {
                feet.loaded = [true; 2];
                continue;
            }

            let loaded = [BodyPart::LeftFoot, BodyPart::RightFoot].map(|part| {
                let sole = &self.world.bodies[fighter.bodies[part.index()]];
                floor_load(&self.world, sole.colliders()[0]).impulse >= 0.25
            });
            // Require a new load on a sole. The cooldown coalesces a two-foot plant
            // and suppresses rapid contact chatter on a dragging foot.
            if (0..2).any(|side| loaded[side] && !feet.loaded[side])
                && feet.last.is_none_or(|tick| self.tick - tick >= 9)
            {
                feet.last = Some(self.tick);
            }
            feet.loaded = loaded;
        }
    }

    /// Most recent qualifying landing on a solid deck, as round tick and upward impulse in N·s.
    pub fn last_landing(&self, id: FighterId) -> Option<(u64, u8)> {
        self.landings[id as usize]
    }

    pub(super) fn record_landings(&mut self, approach: &[f32; 8]) -> [f32; 8] {
        let mut damage = [0.; 8];
        let moving_deck = self.world.has_active_kinematics();
        for &id in self.fighter_ids() {
            let slot = id as usize;
            let last = self.landings[slot];
            // Resting weight and rolling contacts can span many solves. Require downward
            // motion before impact and give each fall a quarter second to settle.
            if (!moving_deck && approach[slot] > -1.5)
                || last.is_some_and(|(tick, _)| self.tick - tick < 15)
            {
                continue;
            }
            let rig = &self.fighters[slot].bodies;
            if !self.world.bodies[rig[BodyPart::Pelvis.index()]].is_enabled() {
                continue;
            }
            let mut load = FloorLoad::default();
            for handle in rig.iter().flat_map(|&h| self.world.bodies[h].colliders()) {
                let part = floor_load(&self.world, *handle);
                load.impulse += part.impulse;
                load.weighted_surface_velocity += part.weighted_surface_velocity;
            }
            if load.impulse < 12. {
                continue;
            }
            let closing = load.weighted_surface_velocity / load.impulse - approach[slot];
            if closing < 1.5 {
                continue;
            }
            self.landings[slot] = Some((self.tick, load.impulse.round().min(255.) as u8));
            // A missed dive already assesses its own landing. All limbs of an ordinary
            // fall share this contact event so knees buckling cannot charge it again.
            if self.fighters[slot].kick.drop_rules().is_none() {
                let rules = &self.combat.landing;
                let excess = (closing - rules.safe_speed_m_s).max(0.);
                let absorbed = (load.impulse / rules.full_impulse_n_s).min(1.);
                damage[slot] = (excess * rules.damage_per_m_s * absorbed).min(rules.maximum_damage);
            }
        }
        damage
    }
}

#[derive(Default)]
struct FloorLoad {
    impulse: f32,
    weighted_surface_velocity: f32,
}

fn floor_load(world: &PhysicsWorld, limb: rapier3d::prelude::ColliderHandle) -> FloorLoad {
    let mut load = FloorLoad::default();
    for pair in world
        .narrow_phase
        .contact_pairs_with(limb)
        .filter(|p| p.has_any_active_contact)
    {
        let first = pair.collider1 == limb;
        let other = if first {
            pair.collider2
        } else {
            pair.collider1
        };
        let surface = &world.colliders[other];
        if surface.is_sensor()
            || !surface.is_enabled()
            || surface
                .parent()
                .is_some_and(|h| world.bodies[h].is_dynamic())
        {
            continue;
        }
        for manifold in &pair.manifolds {
            let normal_y = if first {
                -manifold.data.normal.y
            } else {
                manifold.data.normal.y
            };
            if normal_y >= 0.7 {
                for point in &manifold.points {
                    let impulse = normal_y * point.data.impulse;
                    load.impulse += impulse;
                    if let Some(deck) = surface
                        .parent()
                        .map(|h| &world.bodies[h])
                        .filter(|b| b.is_kinematic())
                    {
                        let local = if first {
                            point.local_p2
                        } else {
                            point.local_p1
                        };
                        let at = surface.position() * local;
                        load.weighted_surface_velocity += impulse * deck.velocity_at_point(&at).y;
                    }
                }
            }
        }
    }
    load
}
