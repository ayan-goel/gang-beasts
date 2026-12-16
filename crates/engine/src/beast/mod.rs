//! Gang Beasts-style active ragdoll.
//!
//! The controller follows the structure the research identifies in the shipped
//! game: a ragdoll of spheres and capsules, carried by a ball rolled under the
//! hips, kept upright and aimed by capped steering forces rather than animation
//! (see docs/research/gang-beasts-mechanics.md §2 and §10). Every body movement
//! is physical; nothing here sets a pose directly.

pub(crate) mod drive;
pub(crate) mod rig;
mod tuning;

#[cfg(test)]
mod tests;

pub use tuning::BeastTuning;

use crate::BodyPart;
use crate::physics::PhysicsWorld;
use drive::{align_chain, group_angvel, rotation_error, spin_group};
use rapier3d::prelude::*;

/// Coarse physical stance. Combat layers read this to decide what a fighter can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance {
    /// Ball on the ground, balance and steering active.
    Standing,
    /// Ball off the ground; balance continues at reduced strength.
    Airborne,
    /// Toppled: balance released so the fall completes, ball retracted.
    Down,
    /// Climbing back to the feet after a non-knockout fall.
    Rising,
    /// No muscle at all, used for knockouts. Only `revive` leaves it.
    Limp,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BeastInput {
    /// World-space XZ intent, magnitude up to 1.
    pub direction: [f32; 2],
    pub run: bool,
    pub jump: bool,
}

/// Arm targets requested by combat layers for one tick, as world directions
/// from the shoulder. `None` leaves the arm in its idle hang.
#[derive(Clone, Copy, Debug, Default)]
pub struct ArmCommand {
    pub reach: Option<Vector<Real>>,
    /// Elbow bend in radians; 0 is a straight arm.
    pub bend: f32,
    /// Multiplies the arm torque budget, for strikes and lifts.
    pub strength: f32,
    /// Multiplies the steering rate. A strike snaps toward its target at full
    /// speed instead of easing in, so the fist is still fast when it lands.
    pub snap: f32,
}

pub struct Beast {
    pub slot: usize,
    pub body: rig::Body,
    pub stance: Stance,
    input: BeastInput,
    jump_was_held: bool,
    stance_ticks: u32,
    tilt_ticks: u16,
    airborne_ticks: u16,
    jump_cooldown: u16,
    facing: f32,
    gait_phase: f32,
    /// Horizontal speed command the ball is rolling at, relative to its support.
    rolling: Vector<Real>,
    pub grounded: bool,
    pub ground_normal: Vector<Real>,
    pub arms: [ArmCommand; 2],
    /// Multiplier on balance strength: 1 normally, lowered briefly by hits.
    pub tone: f32,
    pub stoop: bool,
    pub pitch: f32,
    compression: f32,
}

impl Beast {
    pub fn spawn(
        world: &mut PhysicsWorld,
        slot: usize,
        feet: [f32; 3],
        yaw: f32,
        tuning: &BeastTuning,
    ) -> Self {
        Self {
            slot,
            body: rig::insert(world, slot, feet, yaw, &tuning.ball),
            stance: Stance::Standing,
            input: BeastInput::default(),
            jump_was_held: false,
            stance_ticks: 0,
            tilt_ticks: 0,
            airborne_ticks: 0,
            jump_cooldown: 0,
            facing: yaw,
            gait_phase: 0.0,
            rolling: Vector::zeros(),
            grounded: true,
            ground_normal: Vector::y(),
            arms: [ArmCommand::default(); 2],
            tone: 1.0,
            stoop: false,
            pitch: 0.,
            compression: 0.,
        }
    }

    pub fn set_input(&mut self, input: BeastInput) {
        self.input = input;
    }

    pub fn part(&self, part: BodyPart) -> RigidBodyHandle {
        self.body.parts[part.index()]
    }

    /// Heading the beast is steering toward, radians about +Y from -Z.
    pub fn facing(&self) -> f32 {
        self.facing
    }

    /// Turn toward a world direction, as punch targeting does so a strike
    /// thrown at someone slightly off to the side still squares up to them.
    pub fn face_towards(&mut self, direction: Vector<Real>) {
        if direction.x.abs() + direction.z.abs() > 1e-4 {
            self.facing = (-direction.x).atan2(-direction.z);
        }
    }

    pub fn forward(&self) -> Vector<Real> {
        vector![-self.facing.sin(), 0.0, -self.facing.cos()]
    }

    pub fn position(&self, world: &PhysicsWorld, part: BodyPart) -> Point<Real> {
        *world.bodies[self.part(part)].center_of_mass()
    }

    /// Centre of mass of the fifteen visible parts.
    pub fn center_of_mass(&self, world: &PhysicsWorld) -> Point<Real> {
        let mut sum = Vector::zeros();
        let mut mass = 0.0;
        for h in &self.body.parts {
            let rb = &world.bodies[*h];
            sum += rb.center_of_mass().coords * rb.mass();
            mass += rb.mass();
        }
        Point::from(sum / mass)
    }

    pub fn velocity(&self, world: &PhysicsWorld) -> Vector<Real> {
        let mut sum = Vector::zeros();
        let mut mass = 0.0;
        for h in &self.body.parts {
            let rb = &world.bodies[*h];
            sum += rb.linvel() * rb.mass();
            mass += rb.mass();
        }
        sum / mass
    }

    /// Angle between the pelvis' up axis and world up.
    pub fn tilt(&self, world: &PhysicsWorld) -> f32 {
        let up = world.bodies[self.part(BodyPart::Pelvis)].rotation() * Vector::y();
        up.y.clamp(-1.0, 1.0).acos()
    }

    pub fn is_upright(&self) -> bool {
        matches!(self.stance, Stance::Standing | Stance::Airborne)
    }

    /// Topple immediately, as a big hit or a knockout does.
    pub fn knock_down(&mut self, world: &mut PhysicsWorld) {
        if self.is_upright() || self.stance == Stance::Rising {
            self.enter(world, Stance::Down);
        }
    }

    pub fn go_limp(&mut self, world: &mut PhysicsWorld) {
        self.enter(world, Stance::Limp);
    }

    /// Leave a knockout: start getting up.
    pub fn revive(&mut self, world: &mut PhysicsWorld) {
        if self.stance == Stance::Limp {
            self.enter(world, Stance::Rising);
        }
    }

    fn enter(&mut self, world: &mut PhysicsWorld, stance: Stance) {
        self.stance = stance;
        self.stance_ticks = 0;
        self.tilt_ticks = 0;
        // The ball exists only while the beast is on its feet; lying on it would
        // prop the body up on an invisible bump.
        let ball_active = matches!(stance, Stance::Standing | Stance::Airborne);
        // Change its collision groups rather than disabling the collider: a
        // disabled collider drops the ball's mass, and a massless jointed body
        // injects energy into the solver.
        let groups = if ball_active {
            rig::fighter_groups(self.slot)
        } else {
            InteractionGroups::none()
        };
        if let Some(c) = world.colliders.get_mut(self.body.ball_collider) {
            c.set_collision_groups(groups);
        }
        for (i, handle) in self.body.colliders.iter().enumerate() {
            if rig::is_leg(BodyPart::ALL[i]) {
                world.colliders[*handle]
                    .set_collision_groups(rig::leg_groups(self.slot, ball_active));
            }
        }
        if ball_active {
            self.place_ball(world);
        }
    }

    /// Snap the ball back under the pelvis with the pelvis' velocity, used when
    /// it re-enables after a fall so it does not arrive spinning or lagging.
    fn place_ball(&mut self, world: &mut PhysicsWorld) {
        let pelvis = &world.bodies[self.part(BodyPart::Pelvis)];
        let at = pelvis.position() * point![0.0, -rig::BALL_DROP_M, 0.0];
        let vel = *pelvis.linvel();
        let rot = *pelvis.rotation();
        let ball = &mut world.bodies[self.body.ball];
        ball.set_position(Isometry::from_parts(at.coords.into(), rot), true);
        ball.set_linvel(vel, true);
        ball.set_angvel(Vector::zeros(), true);
        self.rolling = vector![vel.x, 0.0, vel.z];
    }

    /// A fall sensor marks elimination and must never serve as a jump surface.
    fn probe(
        &mut self,
        world: &PhysicsWorld,
        tuning: &BeastTuning,
    ) -> Option<(Point<Real>, Vector<Real>, Option<RigidBodyHandle>)> {
        let own = Group::from_bits_truncate(1 << self.slot);
        let filter = QueryFilter::default()
            .exclude_sensors()
            .groups(InteractionGroups::new(Group::ALL ^ own, Group::ALL ^ own));
        let origin = world.bodies[self.body.ball].translation();
        let ray = Ray::new(Point::from(*origin), -Vector::y());
        let reach = tuning.ball.radius_m + 0.07;
        let (collider, hit) = world.queries.cast_ray_and_get_normal(
            &world.bodies,
            &world.colliders,
            &ray,
            reach,
            true,
            filter,
        )?;
        // Steep faces are walls, not floors; the ball should slide off them.
        if hit.normal.y < 0.6 {
            return None;
        }
        let point = ray.point_at(hit.time_of_impact);
        Some((point, hit.normal, world.colliders[collider].parent()))
    }

    /// Apply this tick's muscles. Call once per fixed tick before the physics step.
    pub fn control(&mut self, world: &mut PhysicsWorld, tuning: &BeastTuning, dt: Real) {
        self.stance_ticks = self.stance_ticks.saturating_add(1);
        self.jump_cooldown = self.jump_cooldown.saturating_sub(1);
        // Compress the existing leg spring when reaching for a prone fighter.
        // Slew the setpoint to avoid turning release into a second jump.
        if self.stoop || self.compression > 0. {
            let goal = if self.stoop { 0.27 } else { 0. };
            let delta = (goal - self.compression).clamp(-0.014, 0.019);
            self.compression += delta;
            let suspension = &mut world
                .impulse_joints
                .get_mut(self.body.suspension, true)
                .unwrap()
                .data;
            suspension.motors[JointAxis::LinY as usize].target_pos += delta;
        }
        let jump_pressed = self.input.jump && !self.jump_was_held;
        self.jump_was_held = self.input.jump;
        let intent = Vector::new(self.input.direction[0], 0.0, self.input.direction[1]);
        let intent = if intent.norm() > 1.0 {
            intent.normalize()
        } else {
            intent
        };
        if intent.norm() > 0.2 {
            self.facing = (-intent.x).atan2(-intent.z);
        }

        match self.stance {
            Stance::Standing | Stance::Airborne => {
                self.balance(world, tuning, dt, intent, jump_pressed)
            }
            Stance::Down => {
                self.limbs(world, tuning, dt, 0.25, 0.0);
                let settled = self.velocity(world).norm() < 1.2;
                if self.stance_ticks >= u32::from(tuning.recovery.down_ticks) && settled {
                    self.enter(world, Stance::Rising);
                }
            }
            Stance::Rising => self.rise(world, tuning, dt),
            Stance::Limp => {}
        }
    }

    fn balance(
        &mut self,
        world: &mut PhysicsWorld,
        tuning: &BeastTuning,
        dt: Real,
        intent: Vector<Real>,
        jump_pressed: bool,
    ) {
        let ground = self.probe(world, tuning);
        self.grounded = ground.is_some();
        if self.grounded {
            self.airborne_ticks = 0;
            if self.stance == Stance::Airborne && self.jump_cooldown == 0 {
                self.stance = Stance::Standing;
            }
        } else {
            self.airborne_ticks = self.airborne_ticks.saturating_add(1);
            if self.airborne_ticks > tuning.jump.coyote_ticks {
                self.stance = Stance::Airborne;
            }
        }
        let parts = self.body.parts;
        let ball_center = Point::from(*world.bodies[self.body.ball].translation());
        let support_vel = ground
            .and_then(|(p, _, body)| body.map(|b| world.bodies[b].velocity_at_point(&p)))
            .unwrap_or_else(Vector::zeros);
        if let Some((_, normal, _)) = ground {
            self.ground_normal = normal;
        }

        // Locomotion: roll the ball at a speed that chases the intent from the
        // beast's actual motion, so knockback carries and is braked smoothly
        // instead of being cancelled the tick it lands.
        let speed = if self.input.run {
            tuning.movement.run_m_s
        } else {
            tuning.movement.walk_m_s
        };
        // Measure travel at the ball, not the trunk: balance corrections swing
        // the trunk over the ball, and feeding that sway back into the drive
        // makes the beast chase its own wobble across the floor.
        let ball_vel = world.bodies[self.body.ball].linvel() - support_vel;
        let actual = vector![ball_vel.x, 0.0, ball_vel.z];
        let com = self.center_of_mass(world);
        let lean_offset = vector![com.x - ball_center.x, 0.0, com.z - ball_center.z];
        let desired = intent * speed;
        if self.grounded {
            let accel = if desired.norm() > 0.1 && desired.dot(&actual) >= 0.0 {
                tuning.movement.accel_m_s2
            } else {
                tuning.movement.brake_m_s2
            };
            let change = desired - actual;
            let step = accel * dt;
            let change = if change.norm() > step {
                change.normalize() * step
            } else {
                change
            };
            // Like a segway, roll toward wherever the mass is drifting so the
            // ball stays under it (HFF's horizontal stabilizer does the same).
            self.rolling = actual + change + lean_offset * (tuning.upright.center_per_s * dt);
            let spin = self.ground_normal.cross(&self.rolling) / tuning.ball.radius_m;
            world.bodies[self.body.ball].set_angvel(spin, true);
        } else {
            // A little air steering; Gang Beasts' jumps commit you to an arc.
            let change = desired - actual;
            let step = tuning.movement.air_accel_m_s2 * dt;
            let change = if change.norm() > step {
                change.normalize() * step
            } else {
                change
            };
            for h in &parts {
                let rb = &mut world.bodies[*h];
                let m = rb.mass();
                rb.apply_impulse(change * m, true);
            }
        }

        // Jump: one velocity change for the whole body, so it leaves as a unit.
        if jump_pressed
            && self.jump_cooldown == 0
            && self.airborne_ticks <= tuning.jump.coyote_ticks
        {
            for h in parts.iter().chain(std::iter::once(&self.body.ball)) {
                let rb = &mut world.bodies[*h];
                let mut v = *rb.linvel();
                v.y = v.y.max(support_vel.y) + tuning.jump.launch_m_s;
                rb.set_linvel(v, true);
            }
            self.jump_cooldown = tuning.jump.cooldown_ticks;
            self.stance = Stance::Airborne;
            self.airborne_ticks = tuning.jump.coyote_ticks + 1;
        }

        // Upright: rotate the whole body rigidly about the ball's contact point
        // toward vertical, leaning slightly into a run. Rigid group rotation
        // avoids fighting the joints, which is what makes per-segment spring
        // torques jitter at this tick rate.
        // Pivot on the ball's centre: the suspension anchor sits there, so a
        // rigid rotation about it never drags the ball sideways.
        let pivot = if self.grounded {
            ball_center
        } else {
            self.center_of_mass(world)
        };
        let pivot_vel = if self.grounded {
            *world.bodies[self.body.ball].linvel()
        } else {
            self.velocity(world)
        };
        let pelvis_rot = *world.bodies[parts[BodyPart::Pelvis.index()]].rotation();
        let up = pelvis_rot * Vector::y();
        let lean_dir = if actual.norm() > 0.3 {
            actual.normalize()
        } else {
            Vector::zeros()
        };
        let lean = tuning.movement.run_lean_deg.to_radians()
            * (actual.norm() / tuning.movement.run_m_s).min(1.0);
        let target_up = (Vector::y() * lean.cos() + lean_dir * lean.sin()).normalize();
        // Balance state is the line from the pivot to the centre of mass, the
        // inverted pendulum itself. Individual segments zigzag as limbs move,
        // but this line only tips when the beast as a whole is tipping.
        let (lean_now, omega) = if self.grounded {
            let arm = self.center_of_mass(world) - pivot;
            let lever = arm.norm().max(0.2);
            let rel_vel = self.velocity(world) - pivot_vel;
            (arm / lever, arm.cross(&rel_vel) / (lever * lever))
        } else {
            // In the air there is no pivot to balance over; hold the trunk
            // (hips to chest) vertical instead.
            let hips = world.bodies[parts[BodyPart::Pelvis.index()]].center_of_mass();
            let chest = world.bodies[parts[BodyPart::Chest.index()]].center_of_mass();
            let spin = |part: BodyPart| {
                let rb = &world.bodies[parts[part.index()]];
                rb.angvel() * rb.mass()
            };
            let trunk = (chest - hips).try_normalize(1e-6).unwrap_or(up);
            (
                trunk,
                (spin(BodyPart::Pelvis) + spin(BodyPart::Chest)) / 20.0,
            )
        };
        let mut tilt_error = rotation_error(lean_now, target_up);
        tilt_error.y = 0.0;
        let omega_tilt = vector![omega.x, 0.0, omega.z];
        let strength = self.tone
            * if self.grounded {
                1.0
            } else {
                tuning.upright.air_fraction
            };
        let delta = (tilt_error * tuning.upright.rate_per_s - omega_tilt) * tuning.upright.blend;

        spin_group(
            &mut world.bodies,
            &parts,
            pivot,
            delta,
            tuning.upright.max_torque_nm * strength,
            dt,
        );
        // Keep the hips themselves level so the trunk stacks on them.
        let pelvis = parts[BodyPart::Pelvis.index()];
        let mut hip_error = rotation_error(up, Vector::y());
        hip_error.y = 0.0;
        let hip_omega = *world.bodies[pelvis].angvel();
        let hip_delta = (hip_error * tuning.posture.spine_rate_per_s
            - vector![hip_omega.x, 0.0, hip_omega.z])
            * 0.5;
        let hip_pivot = *world.bodies[pelvis].center_of_mass();
        spin_group(
            &mut world.bodies,
            &[pelvis],
            hip_pivot,
            hip_delta,
            tuning.posture.spine_max_torque_nm * 0.5 * strength,
            dt,
        );

        // Yaw toward the facing. Turning is a separate budget so a beast can
        // still swivel while its balance is saturated by a shove.
        let forward = pelvis_rot * -Vector::z();
        let current_yaw = (-forward.x).atan2(-forward.z);
        let yaw_error = wrap(self.facing - current_yaw);
        let yaw_rate = (yaw_error * tuning.turn.rate_per_s).clamp(
            -tuning.turn.max_yaw_rate_rad_s,
            tuning.turn.max_yaw_rate_rad_s,
        );
        let center = self.center_of_mass(world);
        let omega_yaw = group_angvel(&world.bodies, &parts, center, self.velocity(world)).y;
        spin_group(
            &mut world.bodies,
            &parts,
            center,
            vector![0.0, (yaw_rate - omega_yaw) * 0.7, 0.0],
            tuning.turn.max_torque_nm * self.tone,
            dt,
        );

        self.limbs(world, tuning, dt, self.tone, actual.norm());

        // A beast that tips past the limit despite full effort has fallen.
        let tilt = up.y.clamp(-1.0, 1.0).acos();
        if tilt > tuning.upright.fall_tilt_deg.to_radians() {
            self.tilt_ticks += 1;
            if self.tilt_ticks >= tuning.upright.fall_ticks {
                self.enter(world, Stance::Down);
            }
        } else {
            self.tilt_ticks = 0;
        }
    }

    /// Spine, neck, arms and legs. `effort` scales every budget; `speed` drives
    /// the waddle so stubby legs swing in time with the rolling ball.
    fn limbs(
        &mut self,
        world: &mut PhysicsWorld,
        tuning: &BeastTuning,
        dt: Real,
        effort: f32,
        speed: f32,
    ) {
        let p = &tuning.posture;
        let parts = self.body.parts;
        let h = |part: BodyPart| parts[part.index()];
        let pelvis = h(BodyPart::Pelvis);
        let chest = h(BodyPart::Chest);
        let pelvis_iso = *world.bodies[pelvis].position();
        let chest_iso = *world.bodies[chest].position();
        let up = Vector::y();

        // Spine: chest and everything hung from it stack over the pelvis.
        let waist = pelvis_iso * point![0.0, 0.12, 0.0];
        let upper: [RigidBodyHandle; 8] = [
            chest,
            h(BodyPart::Head),
            h(BodyPart::LeftUpperArm),
            h(BodyPart::RightUpperArm),
            h(BodyPart::LeftForearm),
            h(BodyPart::RightForearm),
            h(BodyPart::LeftHand),
            h(BodyPart::RightHand),
        ];
        let spine_target = ((pelvis_iso.rotation * up).lerp(&up, 0.5)
            + self.forward() * (self.compression * 1.65 + self.pitch))
            .normalize();
        align_chain(
            &mut world.bodies,
            &upper,
            Some(pelvis),
            waist,
            chest_iso.rotation * up,
            spine_target,
            p.spine_rate_per_s,
            p.spine_max_torque_nm * effort,
            dt,
        );

        let neck = chest_iso * point![0.0, 0.18, 0.0];
        let head_rot = *world.bodies[h(BodyPart::Head)].rotation();
        align_chain(
            &mut world.bodies,
            &[h(BodyPart::Head)],
            Some(chest),
            neck,
            head_rot * up,
            (up + self.forward() * self.pitch * 1.5).normalize(),
            p.neck_rate_per_s,
            p.neck_max_torque_nm * effort,
            dt,
        );

        // Arms: idle hang slightly forward of the body, or a combat target.
        let chest_iso = *world.bodies[chest].position();
        let forward = chest_iso.rotation * -Vector::z();
        let right = chest_iso.rotation * Vector::x();
        for (side, (upper_arm, fore, hand, sign)) in [
            (
                BodyPart::LeftUpperArm,
                BodyPart::LeftForearm,
                BodyPart::LeftHand,
                -1.0f32,
            ),
            (
                BodyPart::RightUpperArm,
                BodyPart::RightForearm,
                BodyPart::RightHand,
                1.0f32,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let command = self.arms[side];
            let shoulder = chest_iso * point![0.24 * sign, 0.18, 0.0];
            let idle = (-up + forward * 0.35 + right * (0.12 * sign)).normalize();
            let target = command.reach.unwrap_or(idle);
            let strength = if command.reach.is_some() {
                command.strength.max(0.0)
            } else {
                1.0
            };
            let chain = [h(upper_arm), h(fore), h(hand)];
            let tip = world.bodies[h(hand)].center_of_mass();
            let current = (tip - shoulder).try_normalize(1e-6).unwrap_or(-up);
            let rate = p.arm_rate_per_s * command.snap.max(1.0);
            align_chain(
                &mut world.bodies,
                &chain,
                Some(chest),
                shoulder,
                current,
                target,
                rate,
                p.arm_max_torque_nm * effort * strength,
                dt,
            );
            // Elbow: bend the forearm off the upper arm's line toward forward.
            let upper_iso = *world.bodies[h(upper_arm)].position();
            let elbow = upper_iso * point![0.0, -0.14, 0.0];
            let upper_dir = upper_iso.rotation * -up;
            let bend_axis = upper_dir
                .cross(&forward)
                .try_normalize(1e-4)
                .unwrap_or(right);
            let bend = command.bend.max(0.15);
            let fore_target = nalgebra::UnitQuaternion::from_axis_angle(
                &nalgebra::Unit::new_normalize(-bend_axis),
                bend,
            ) * upper_dir;
            let fore_tip = world.bodies[h(hand)].center_of_mass();
            let fore_current = (fore_tip - elbow).try_normalize(1e-6).unwrap_or(upper_dir);
            align_chain(
                &mut world.bodies,
                &[h(fore), h(hand)],
                Some(h(upper_arm)),
                elbow,
                fore_current,
                fore_target,
                p.arm_rate_per_s,
                p.arm_max_torque_nm * 0.6 * effort * strength.max(0.5),
                dt,
            );
        }

        // Legs: a short waddle locked to distance travelled. The legs carry no
        // weight (the ball does), so this is presentation through physics.
        self.gait_phase = (self.gait_phase + speed * dt / p.stride_m * std::f32::consts::PI)
            % std::f32::consts::TAU;
        let amplitude = p.stride_rad * (speed / 2.0).min(1.0);
        let pelvis_iso = *world.bodies[pelvis].position();
        let pelvis_right = pelvis_iso.rotation * Vector::x();
        let pelvis_down = pelvis_iso.rotation * -up;
        for (thigh, shin, foot, sign, phase) in [
            (
                BodyPart::LeftThigh,
                BodyPart::LeftShin,
                BodyPart::LeftFoot,
                -1.0f32,
                0.0f32,
            ),
            (
                BodyPart::RightThigh,
                BodyPart::RightShin,
                BodyPart::RightFoot,
                1.0f32,
                std::f32::consts::PI,
            ),
        ] {
            let swing = amplitude * (self.gait_phase + phase).sin();
            let hip = pelvis_iso * point![0.10 * sign, -0.08, 0.0];
            let target = nalgebra::UnitQuaternion::from_axis_angle(
                &nalgebra::Unit::new_normalize(pelvis_right),
                swing,
            ) * pelvis_down;
            let tip = world.bodies[h(foot)].center_of_mass();
            let current = (tip - hip).try_normalize(1e-6).unwrap_or(pelvis_down);
            align_chain(
                &mut world.bodies,
                &[h(thigh), h(shin), h(foot)],
                Some(pelvis),
                hip,
                current,
                target,
                p.leg_rate_per_s,
                p.leg_max_torque_nm * effort,
                dt,
            );
            let knee = world.bodies[h(thigh)].position() * point![0.0, -0.08, 0.0];
            let thigh_dir = world.bodies[h(thigh)].rotation() * -up;
            let lift = (amplitude * 0.8 * (self.gait_phase + phase).cos()).max(0.0);
            let shin_target = nalgebra::UnitQuaternion::from_axis_angle(
                &nalgebra::Unit::new_normalize(-pelvis_right),
                lift,
            ) * thigh_dir;
            let shin_tip = world.bodies[h(foot)].center_of_mass();
            let shin_current = (shin_tip - knee).try_normalize(1e-6).unwrap_or(thigh_dir);
            align_chain(
                &mut world.bodies,
                &[h(shin), h(foot)],
                Some(h(thigh)),
                knee,
                shin_current,
                shin_target,
                p.leg_rate_per_s,
                p.leg_max_torque_nm * 0.5 * effort,
                dt,
            );
        }
    }

    /// Get up from a non-knockout fall: lift the trunk to standing height and
    /// rotate it upright, ramping effort so it reads as climbing up rather than
    /// snapping. The ball returns once the pelvis is high and level enough.
    fn rise(&mut self, world: &mut PhysicsWorld, tuning: &BeastTuning, dt: Real) {
        let r = &tuning.recovery;
        let ramp = (self.stance_ticks as f32 / f32::from(r.rise_ticks.max(1))).min(1.0);
        self.limbs(world, tuning, dt, 0.4 + 0.6 * ramp, 0.0);
        let parts = self.body.parts;
        let pelvis = parts[BodyPart::Pelvis.index()];
        let pelvis_pos = *world.bodies[pelvis].center_of_mass();
        let own = Group::from_bits_truncate(1 << self.slot);
        let filter = QueryFilter::default()
            .exclude_sensors()
            .groups(InteractionGroups::new(Group::ALL ^ own, Group::ALL ^ own));
        let floor = world
            .queries
            .cast_ray(
                &world.bodies,
                &world.colliders,
                &Ray::new(pelvis_pos, -Vector::y()),
                1.5,
                true,
                filter,
            )
            .map(|(_, toi)| pelvis_pos.y - toi);
        let Some(floor) = floor else {
            // Nothing under us (falling off the stage): stay down.
            return;
        };
        let stand_height = rig::SEGMENTS[BodyPart::Pelvis.index()].center[1];
        let target_y = floor + stand_height;
        let vel = self.velocity(world);
        let mass: f32 = parts.iter().map(|h| world.bodies[*h].mass()).sum();
        // Support force: gravity compensation plus a critically damped climb.
        let want = (target_y - pelvis_pos.y) * r.lift_rate_per_s - vel.y;
        let force =
            (mass * (9.81 + want * r.lift_rate_per_s)).clamp(0.0, r.max_lift_force_n * ramp);
        for (part, share) in [
            (BodyPart::Pelvis, 0.45),
            (BodyPart::Chest, 0.4),
            (BodyPart::Head, 0.15),
        ] {
            world.bodies[parts[part.index()]].apply_impulse(Vector::y() * force * share * dt, true);
        }
        let up = world.bodies[pelvis].rotation() * Vector::y();
        let mut error = rotation_error(up, Vector::y());
        error.y = 0.0;
        let omega = group_angvel(
            &world.bodies,
            &parts,
            pelvis_pos,
            *world.bodies[pelvis].linvel(),
        );
        let delta = (error * tuning.upright.rate_per_s * 0.6 - vector![omega.x, 0.0, omega.z])
            * tuning.upright.blend;
        spin_group(
            &mut world.bodies,
            &parts,
            pelvis_pos,
            delta,
            tuning.upright.max_torque_nm * ramp,
            dt,
        );
        let tilt = up.y.clamp(-1.0, 1.0).acos();
        let ball_clear = pelvis_pos.y - floor > rig::BALL_DROP_M + tuning.ball.radius_m - 0.04;
        if tilt < r.stand_tilt_deg.to_radians() && ball_clear {
            self.enter(world, Stance::Standing);
        }
    }
}

fn wrap(angle: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    (angle + std::f32::consts::PI).rem_euclid(tau) - std::f32::consts::PI
}
