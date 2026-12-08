use super::{Duel, FighterId};
use crate::{BodyPart, Hand, arena::Landing};
use rapier3d::prelude::*;

#[derive(Clone, Copy, Default)]
pub(super) struct Pull {
    pub held: bool,
    pub handstand: bool,
    pub braced_feet: [bool; 2],
    support: Option<RigidBodyHandle>,
    crossing: bool,
    driven_ticks: u16,
    wall_height: Option<f32>,
}

#[derive(Clone, Copy)]
pub(super) struct LedgeSpring {
    last_press: Option<(u64, RigidBodyHandle)>,
    pending: bool,
    strength: f32,
}

impl Default for LedgeSpring {
    fn default() -> Self {
        Self {
            last_press: None,
            pending: false,
            strength: 1.,
        }
    }
}

impl LedgeSpring {
    pub fn clear_input(&mut self) {
        self.last_press = None;
        self.pending = false;
    }
}

impl Duel {
    fn landing(&self, id: FighterId) -> Option<(Landing, Option<Point<Real>>)> {
        let map = self.arena.as_ref()?;
        let movement = self.fighters[id as usize].walking.movement_intent();
        let hands = [Hand::Left, Hand::Right];
        if let Some((rim, _, anchor)) = hands.into_iter().find_map(|h| self.grips.lip_anchor(id, h))
        {
            return Some((
                map.landing(&self.world, rim, anchor, movement, self.tick + 1)?,
                None,
            ));
        }
        // Each palm retains its own body-local contact. Hoist from the highest actual
        // grip; holding a stationary pair of hands cannot ratchet the fighter up a wall.
        let (object, anchor, at) = hands
            .into_iter()
            .filter_map(|h| {
                let (object, body, anchor) = self.grips.wall_anchor(id, h)?;
                Some((object, anchor, self.world.bodies[body].position() * anchor))
            })
            .max_by(|a, b| a.2.y.total_cmp(&b.2.y))?;
        let landing = map.landing(&self.world, object, anchor, movement, self.tick + 1)?;
        let below_rim = at.y < landing.edge.y - 0.1;
        Some((landing, below_rim.then_some(at)))
    }

    pub(super) fn register_spring_press(&mut self, id: FighterId) {
        let Some((landing, None)) = self.landing(id) else {
            return;
        };
        let spring = &mut self.springs[id as usize];
        let window = u64::from(self.grips.mantle_tuning().spring_window_ticks);
        spring.pending |= spring.last_press.is_some_and(|(at, body)| {
            body == landing.body && self.tick > at && self.tick - at <= window
        });
        spring.last_press = Some((self.tick, landing.body));
    }

    pub(super) fn spring_from_ledge(&mut self, id: FighterId) {
        let i = id as usize;
        if self.springs[i].last_press.is_none() && self.springs[i].strength == 1. {
            return;
        }
        let fighter = &self.fighters[i];
        if fighter.walking.state.feet.contains(&true) && fighter.has_stage_footing(&self.world) {
            self.springs[i] = LedgeSpring::default();
            return;
        }
        if !std::mem::take(&mut self.springs[i].pending) {
            return;
        }
        let Some((landing, None)) = self.landing(id) else {
            return;
        };
        let hip = *self.world.bodies[fighter.bodies[BodyPart::Pelvis.index()]].center_of_mass();
        if hip.y >= landing.edge.y
            || self.springs[i].last_press.map(|(_, b)| b) != Some(landing.body)
            || !landing.clear(&self.world, &fighter.bodies, hip)
        {
            return;
        }
        let rules = self.grips.mantle_tuning();
        let speed = rules.spring_speed_m_s * self.springs[i].strength;
        // Only an attached palm can brace this short pull. Keep the impulse in the
        // torso and legs so the existing joint can swing, load up or break naturally.
        for part in [
            BodyPart::Pelvis,
            BodyPart::Chest,
            BodyPart::LeftThigh,
            BodyPart::RightThigh,
            BodyPart::LeftShin,
            BodyPart::RightShin,
        ] {
            let body = &mut self.world.bodies[fighter.bodies[part.index()]];
            body.apply_impulse(Vector::y() * (speed * body.mass()), true);
        }
        self.springs[i].strength *= rules.spring_retained_fraction;
    }

    pub(super) fn pull_from_ledge(&mut self, id: FighterId) -> bool {
        let i = id as usize;
        self.pulls[i].braced_feet = [false; 2];
        if !self.pulls[i].held {
            return false;
        }
        let Some((landing, wall)) = self.landing(id) else {
            self.pulls[i] = Pull {
                held: true,
                ..Default::default()
            };
            return false;
        };
        let fighter = &self.fighters[i];
        let hip = *self.world.bodies[fighter.bodies[BodyPart::Pelvis.index()]].center_of_mass();
        let height = hip.y - landing.edge.y;
        let depth = (hip - landing.edge).dot(&landing.inward);
        let pull = &mut self.pulls[i];
        if pull.support != Some(landing.body) {
            if height > 0.12 || depth > 0.12 {
                return false;
            }
            *pull = Pull {
                held: true,
                support: Some(landing.body),
                handstand: pull.handstand,
                ..Default::default()
            };
        }
        if !landing.clear(&self.world, &fighter.bodies, hip) {
            return false;
        }
        let hands = [Hand::Left, Hand::Right].map(|h| {
            self.grips
                .lip_anchor(id, h)
                .or_else(|| self.grips.wall_anchor(id, h))
                .is_some_and(|(_, b, _)| b == landing.body)
        });
        pull.crossing |= height > 0.2;
        // Shallow torso contact can tip back off the lip as the hands release.
        // Keep the grip until the pelvis has room for the grounded get-up.
        if !pull.handstand
            && pull.crossing
            && height > 0.12
            && depth > 0.38
            && fighter.weight_on(&self.world, landing.body)
        {
            for h in [Hand::Left, Hand::Right] {
                if hands[h as usize] {
                    self.grips.release(&mut self.world, id, h);
                    self.fighters[i].hands.set(h, false);
                }
            }
            *pull = Pull::default();
            return false;
        }
        // Each higher physical handhold starts another pull. The final mantle needs
        // its normal travel budget even after a long ascent; stamina spans them all.
        if let Some(anchor) = wall {
            let height = self.world.bodies[landing.body]
                .position()
                .inverse_transform_point(&anchor)
                .y;
            if pull
                .wall_height
                .is_none_or(|previous| height > previous + 0.1)
            {
                pull.wall_height = Some(height);
                pull.driven_ticks = 0;
            }
        } else if pull.wall_height.take().is_some() {
            pull.driven_ticks = 0;
        }
        let tuning = self.grips.mantle_tuning();
        if pull.driven_ticks >= tuning.maximum_ticks || !self.grips.spend_pull(id) {
            return false;
        }
        pull.driven_ticks += 1;
        let cap = if hands == [true; 2] {
            tuning.two_hand_force_n
        } else {
            tuning.one_hand_force_n
        };
        if let Some(anchor) = wall {
            self.climb_wall(id, &landing, anchor, hands, cap);
            return true;
        }
        if pull.handstand {
            super::super::mantle_drive::handstand(
                &mut self.world,
                &fighter.bodies,
                &landing,
                pull.crossing,
                cap,
                tuning,
                self.physics.gravity_y,
            );
            return true;
        }
        super::super::mantle_drive::drive(
            &mut self.world,
            &fighter.bodies,
            &landing,
            pull.crossing,
            cap,
            tuning,
            self.physics.gravity_y,
        );
        true
    }

    fn climb_wall(
        &mut self,
        id: FighterId,
        landing: &Landing,
        anchor: Point<Real>,
        attached: [bool; 2],
        cap: f32,
    ) {
        let fighter = &self.fighters[id as usize];
        let world = &mut self.world;
        let tuning = self.grips.mantle_tuning();
        self.pulls[id as usize].braced_feet =
            super::super::mantle_drive::brace_feet(world, &fighter.bodies, landing, tuning);
        let speed = tuning.speed_m_s;
        let mass: f32 = fighter.bodies.iter().map(|&h| world.bodies[h].mass()).sum();
        let hip = fighter.bodies[BodyPart::Pelvis.index()];
        let chest = fighter.bodies[BodyPart::Chest.index()];
        let target = anchor - landing.inward * 0.32 - Vector::y() * 0.16;
        let supported_velocity = world.bodies[landing.body].velocity_at_point(&target);
        let lift = ((target - world.bodies[hip].center_of_mass()) * 5.).cap_magnitude(speed);
        let force = ((supported_velocity + lift - world.bodies[hip].linvel()) * 8.
            - Vector::y() * self.physics.gravity_y)
            * mass;
        let impulse = force.cap_magnitude(cap) * crate::TICK_SECONDS;
        world.bodies[hip].apply_impulse(impulse * 0.70, true);
        world.bodies[chest].apply_impulse(impulse * 0.30, true);
        for hand in [Hand::Left, Hand::Right] {
            let punch_grab = fighter.hands.punch_grab(hand);
            if attached[hand as usize] || fighter.hands.state(hand).phase != crate::HandPhase::Reach
            {
                continue;
            }
            let wrist = fighter.bodies[hand.body().index()];
            let palm = *world.bodies[wrist].center_of_mass();
            let depth = (anchor - palm).dot(&landing.inward);
            let extra = if punch_grab {
                tuning.punch_grab_height_m
            } else {
                0.
            };
            let height = (anchor.y + 0.45 + extra).min(landing.edge.y) - palm.y;
            let goal = palm + landing.inward * (depth - 0.045) + Vector::y() * height;
            let reach = (goal - palm) * fighter.hands.tuning.stiffness_nm_per_rad * 3.
                + (world.bodies[landing.body].velocity_at_point(&goal)
                    - world.bodies[wrist].linvel())
                    * fighter.hands.tuning.damping_nm_s_per_rad
                    * 3.;
            let impulse = reach.cap_magnitude(cap * 0.4) * crate::TICK_SECONDS;
            world.bodies[wrist].apply_impulse(impulse, true);
            world.bodies[chest].apply_impulse_at_point(-impulse, palm, true);
        }
    }
}
