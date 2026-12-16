use super::*;
use crate::character::GripActor;

impl GripActor for Fighter {
    fn parts_for_grip(&self) -> &[RigidBodyHandle; 15] {
        &self.beast.body.parts
    }
    fn hand_for_grip(&self, hand: Hand) -> HandState {
        self.hands[hand as usize].state()
    }
    fn can_reach(&self) -> bool {
        self.vitals.phase == Consciousness::Active
    }
    fn stooping(&self) -> bool {
        self.beast.stoop
    }
    fn opponent_gap(&self) -> f32 {
        // Allow roughly one mitten's radius for low, oblique pickups.
        if self.beast.stoop { 0.095 } else { 0.0 }
    }

    fn punch_grab(&self, _hand: Hand) -> bool {
        false
    }

    fn brace_reach(&self, world: &mut PhysicsWorld, impulse: Vector<Real>) {
        // The ball bears the load in this rig. Using the decorative feet as a
        // reaction surface would spin the knees instead of transferring weight.
        let brace = if self.beast.grounded && self.beast.is_upright() {
            self.beast.body.ball
        } else {
            self.beast.part(BodyPart::Chest)
        };
        world.bodies[brace].apply_impulse(impulse, true);
    }
}

impl Duel {
    pub(super) fn drop_grips(&mut self, owner: FighterId) {
        for hand in [Hand::Left, Hand::Right] {
            self.grips.release(&mut self.world, owner, hand);
        }
    }

    pub(super) fn settle_grips(&mut self) {
        let fighters = &self.fighters;
        self.grips.acquire(
            &mut self.world,
            fighters,
            self.arena.as_ref(),
            self.tick,
            |id| fighters[id as usize].jump,
        );
        self.grips.settle(
            &mut self.world,
            self.physics.solver_iterations,
            |id, world| {
                let f = &fighters[id as usize];
                if !f.can_reach() || !f.beast.grounded || f.beast.stance != Stance::Standing {
                    return None;
                }
                let speed = world.bodies[f.beast.body.ball].linvel().xz().norm();
                Some((speed / self.tuning.movement.walk_m_s).min(1.))
            },
        );
    }
}

impl Duel {
    pub(super) fn assist_lifts(&mut self) {
        let tuning = &self.lift_tuning;
        for (slot, f) in self.fighters.iter().enumerate() {
            if !f.lift
                || f.beast.stoop
                || !f.can_reach()
                || !f.beast.grounded
                || f.beast.stance != Stance::Standing
            {
                continue;
            }
            // Only the stage can brace a lift. Standing on another airborne
            // fighter must not give a pile of players a source of thrust.
            let ball = f.beast.body.ball;
            let ray = Ray::new(
                Point::from(*self.world.bodies[ball].translation()),
                -Vector::y(),
            );
            let filter = QueryFilter::exclude_dynamic().exclude_sensors();
            if self
                .world
                .queries
                .cast_ray(
                    &self.world.bodies,
                    &self.world.colliders,
                    &ray,
                    self.tuning.ball.radius_m + 0.07,
                    true,
                    filter,
                )
                .is_none()
            {
                continue;
            }
            for hand in [Hand::Left, Hand::Right] {
                if !self.grips.attached(FighterId::ALL[slot], hand) {
                    continue;
                }
                let fist = f.beast.part(hand.body());
                let point = *self.world.bodies[fist].center_of_mass();
                let torso = &self.world.bodies[f.beast.part(BodyPart::Chest)];
                let held = self
                    .grip(FighterId::ALL[slot], hand)
                    .filter(|g| {
                        // Two hands on the same fighter can lift through their
                        // extended arms. One wrist alone only carries a limp load.
                        self.fighters[g.target as usize].beast.stance == Stance::Limp
                            || [Hand::Left, Hand::Right].iter().all(|&h| {
                                self.grip(FighterId::ALL[slot], h)
                                    .is_some_and(|grip| grip.target == g.target)
                            })
                    })
                    .map(|g| &self.fighters[g.target as usize]);
                // A limp shoulder can rotate above the rest of the body. Measure
                // the carried mass instead of letting one high wrist end the lift.
                let (height, velocity) =
                    held.map_or((point.y, self.world.bodies[fist].linvel().y), |target| {
                        (
                            target.beast.center_of_mass(&self.world).y,
                            target.beast.velocity(&self.world).y,
                        )
                    });
                // A conscious opponent can brace. Carry them lower so their
                // weight stays ahead of the planted shoulder instead of vaulting over it.
                let clearance = if held.is_some_and(|t| t.beast.stance != Stance::Limp) {
                    0.32
                } else {
                    tuning.lift_chest_clearance_m
                };
                let dy = torso.center_of_mass().y + clearance - height;
                let speed = velocity
                    - if held.is_some_and(|t| t.beast.is_upright()) {
                        f.beast.velocity(&self.world).y
                    } else {
                        torso.velocity_at_point(&point).y
                    };
                let scale =
                    ((dy - speed * if held.is_some() { 0.18 } else { 0.10 }) / 0.22).clamp(0., 1.);
                let lift = Vector::y() * tuning.lift_force_per_hand_n * scale * crate::TICK_SECONDS;
                // Divide a fixed budget between the hand and the dangling load.
                // Release always removes both the grip spring and this assistance.
                if let Some(target) = held {
                    let pelvis = target.beast.part(BodyPart::Pelvis);
                    // Reel a dangling end in toward the shoulders. Otherwise the
                    // long load applies a tipping moment at full arm extension.
                    let offset = torso.center_of_mass() + f.beast.forward() * 0.44
                        - target.beast.center_of_mass(&self.world);
                    let relative = target.beast.velocity(&self.world) - torso.linvel();
                    let reel = (offset * 155. - relative * 36.).cap_magnitude(115.);
                    let guide = vector![reel.x, 0., reel.z] * crate::TICK_SECONDS;
                    self.world.bodies[pelvis].apply_impulse(lift * 0.7 + guide, true);
                    self.world.bodies[fist].apply_impulse(lift * 0.3, true);
                    self.world.bodies[ball].apply_impulse(-guide, true);
                } else {
                    self.world.bodies[fist].apply_impulse(lift, true);
                }
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Pull {
    support: Option<RigidBodyHandle>,
    ticks: u16,
    highest: Option<f32>,
}

impl Duel {
    pub(super) fn pull_up(&mut self) {
        let Some(arena) = &self.arena else {
            return;
        };
        for (slot, f) in self.fighters.iter_mut().enumerate() {
            let owner = FighterId::ALL[slot];
            let anchors = [Hand::Left, Hand::Right].map(|h| {
                self.grips
                    .lip_anchor(owner, h)
                    .or_else(|| self.grips.wall_anchor(owner, h))
            });
            let Some((id, body, anchor)) =
                anchors
                    .into_iter()
                    .flatten()
                    .max_by(|(_, b, a), (_, d, c)| {
                        (self.world.bodies[*b].position() * a)
                            .y
                            .total_cmp(&(self.world.bodies[*d].position() * c).y)
                    })
            else {
                f.pull = Pull::default();
                continue;
            };
            if !f.jump || !f.can_reach() {
                continue;
            }
            let movement = vector![f.direction[0], 0., f.direction[1]];
            let Some(mut landing) = arena.landing(&self.world, id, anchor, movement, self.tick + 1)
            else {
                continue;
            };
            let hip = f.beast.position(&self.world, BodyPart::Pelvis);
            let height = hip.y - landing.edge.y;
            let depth = (hip - landing.edge).dot(&landing.inward);
            if f.pull.support != Some(body) {
                if height > 0.12 || depth > 0.12 {
                    continue;
                }
                f.pull = Pull {
                    support: Some(body),
                    ..Default::default()
                };
            }
            let mut own = [f.beast.body.ball; 16];
            own[..15].copy_from_slice(&f.beast.body.parts);
            if !landing.clear(&self.world, &own, hip) {
                continue;
            }
            let tuning = self.grips.mantle_tuning();
            // A new hold on a moving wall must gain height in local coordinates.
            // Reset the pull timer on progress while preserving fatigue.
            if f.pull.highest.is_none_or(|y| anchor.y > y + 0.10) {
                f.pull.highest = Some(anchor.y);
                f.pull.ticks = 0;
            }
            if f.pull.ticks >= tuning.maximum_ticks || !self.grips.spend_pull(owner) {
                continue;
            }
            f.pull.ticks += 1;
            // A wall hold can raise the hips only as far as that contact.
            // Reaching higher requires a free hand to make a new physical grip.
            let palm = self.world.bodies[body].position() * anchor;
            let below = palm.y < landing.edge.y - 0.12;
            // Once the hips are level with the rim the wrists cannot reach any
            // lower. Push off before releasing so the support ball clears the lip.
            let wall = [Hand::Left, Hand::Right].iter().any(|&h| {
                self.grips
                    .wall_anchor(owner, h)
                    .is_some_and(|(_, b, _)| b == body)
            });
            if !below && height >= 0.0 && depth > -0.45 {
                let relative = f.beast.velocity(&self.world)
                    - self.world.bodies[body].velocity_at_point(&landing.edge);
                let rise =
                    (tuning.spring_speed_m_s - relative.y).clamp(0., tuning.spring_speed_m_s);
                let inward =
                    (tuning.speed_m_s - relative.dot(&landing.inward)).clamp(0., tuning.speed_m_s);
                let velocity =
                    Vector::y() * (rise + if wall { 0.75 } else { 0. }) + landing.inward * inward;
                for &part in &own {
                    let rb = &mut self.world.bodies[part];
                    rb.apply_impulse(velocity * rb.mass(), true);
                }
                for hand in [Hand::Left, Hand::Right] {
                    if anchors[hand as usize].is_some_and(|(_, b, _)| b == body) {
                        self.grips.release(&mut self.world, owner, hand);
                        f.hands[hand as usize].clear();
                    }
                }
                f.pull = Pull::default();
                continue;
            }
            let two = anchors
                .into_iter()
                .all(|a| a.is_some_and(|(_, b, _)| b == body));
            let cap = if two {
                tuning.two_hand_force_n
            } else {
                tuning.one_hand_force_n
            };
            if below {
                for hand in [Hand::Left, Hand::Right] {
                    if anchors[hand as usize].is_some()
                        || f.hands[hand as usize].phase != HandPhase::Reach
                    {
                        continue;
                    }
                    let wrist = f.beast.part(hand.body());
                    let rb = &self.world.bodies[wrist];
                    let point = *rb.center_of_mass();
                    let depth = (palm - point).dot(&landing.inward);
                    let height = (palm.y + 0.49).min(landing.edge.y) - point.y;
                    let delta = landing.inward * (depth - 0.06) + Vector::y() * height;
                    let impulse = (delta * 480. - rb.linvel() * 12.).cap_magnitude(cap * 0.4)
                        * crate::TICK_SECONDS;
                    self.world.bodies[wrist].apply_impulse(impulse, true);
                    self.world.bodies[f.beast.part(BodyPart::Chest)].apply_impulse(-impulse, true);
                }
                landing.edge.y = palm.y - 0.61;
            }
            crate::character::mantle_drive::drive(
                &mut self.world,
                &f.beast.body.parts,
                &landing,
                false,
                cap,
                tuning,
                self.physics.gravity_y,
            );
        }
    }
}
