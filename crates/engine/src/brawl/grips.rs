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
        false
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
            if !f.lift || !f.can_reach() || !f.beast.grounded || f.beast.stance != Stance::Standing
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
                    .map(|g| &self.fighters[g.target as usize])
                    .filter(|target| target.beast.stance == Stance::Limp);
                // A limp shoulder can rotate above the rest of the body. Measure
                // the carried mass instead of letting one high wrist end the lift.
                let (height, velocity) =
                    held.map_or((point.y, self.world.bodies[fist].linvel().y), |target| {
                        (
                            target.beast.center_of_mass(&self.world).y,
                            target.beast.velocity(&self.world).y,
                        )
                    });
                let dy = torso.center_of_mass().y + tuning.lift_chest_clearance_m - height;
                let speed = velocity - torso.velocity_at_point(&point).y;
                let scale = ((dy - speed * 0.10) / 0.22).clamp(0., 1.);
                let lift = Vector::y() * tuning.lift_force_per_hand_n * scale * crate::TICK_SECONDS;
                // Divide a fixed budget between the hand and the dangling load.
                // The grip spring still controls all lateral movement and release.
                if let Some(target) = held {
                    let pelvis = target.beast.part(BodyPart::Pelvis);
                    self.world.bodies[pelvis].apply_impulse(lift * 0.55, true);
                    self.world.bodies[fist].apply_impulse(lift * 0.45, true);
                } else {
                    self.world.bodies[fist].apply_impulse(lift, true);
                }
            }
        }
    }
}
