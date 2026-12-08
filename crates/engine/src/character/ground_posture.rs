use super::{
    BalanceConfig, BodyPart, MotorConfig,
    rig_frame::{ReadRig, WriteRig},
    support::{FootSupport, foot_support},
    walking_controller::WalkingController,
};
use crate::TICK_SECONDS;
use rapier3d::prelude::*;

// A rendered tap can span several fixed steps while the browser catches up.
pub(super) const SIT_HOLD_TICKS: u64 = 21;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pose {
    Sit,
    LieBack,
    Crawl,
    FrontSlide,
}

#[derive(Default)]
pub(super) struct GroundPosture {
    pub sit_press: Option<u64>,
    requested: Option<Pose>,
    ticks: u8,
    pose: Option<Pose>,
    facing: Vector<Real>,
}

impl GroundPosture {
    #[cfg(test)]
    pub fn sliding(&self) -> bool {
        self.pose == Some(Pose::FrontSlide)
    }

    pub fn active(&self) -> bool {
        self.pose.is_some()
    }

    pub(super) fn stage_contact(
        world: &crate::physics::PhysicsWorld,
        bodies: &[RigidBodyHandle; 15],
        balance: &BalanceConfig,
    ) -> Option<FootSupport> {
        use BodyPart::*;
        [
            Pelvis,
            Chest,
            LeftShin,
            RightShin,
            LeftFoot,
            RightFoot,
            LeftForearm,
            RightForearm,
            LeftThigh,
            RightThigh,
        ]
        .into_iter()
        .find_map(|part| {
            foot_support(world, bodies[part.index()], bodies, balance)
                .filter(|s| s.body.is_none_or(|b| !world.bodies[b].is_dynamic()))
        })
    }

    pub fn update(
        &mut self,
        requested: Option<Pose>,
        rig: ReadRig,
        walking: &WalkingController,
        balance: &BalanceConfig,
    ) -> Option<FootSupport> {
        if requested != self.requested {
            self.requested = requested;
            self.ticks = 0;
            self.pose = None;
        }
        let mut pose = requested?;
        self.ticks = self.ticks.saturating_add(1);
        // A single tap retains its strike. The kick hold also leaves time for the grounded flip input.
        let hold = match pose {
            Pose::LieBack => 32,
            Pose::Crawl => 21,
            _ => SIT_HOLD_TICKS as u8,
        };
        if self.ticks < hold {
            return None;
        }
        let contact = Self::stage_contact(rig.world, &rig.parts.bodies, balance);
        let Some(contact) = contact else {
            self.pose = None;
            return None;
        };
        let pelvis = &rig.world.bodies[rig.parts.bodies[BodyPart::Pelvis.index()]];
        let forward = pelvis.rotation() * -Vector::z();
        let run_speed = (pelvis.linvel() - contact.velocity).dot(&walking.movement_intent());
        if self.pose.is_none() {
            self.facing = vector![forward.x, 0., forward.z]
                .try_normalize(0.01)
                .unwrap_or(-Vector::z());
        }
        if pose == Pose::Crawl
            && ((self.pose.is_none() && walking.running() && run_speed >= 2.0)
                || (self.pose == Some(Pose::FrontSlide) && run_speed > 0.85))
        {
            pose = Pose::FrontSlide;
        }
        self.pose = Some(pose);
        Some(contact)
    }

    pub fn drive(
        &mut self,
        rig: &mut WriteRig,
        motors: &mut MotorConfig,
        targets: &mut [Rotation<Real>; 14],
        intent: Vector<Real>,
        contact: Option<FootSupport>,
    ) {
        let (Some(pose), Some(contact)) = (self.pose, contact) else {
            return;
        };
        use BodyPart::*;
        let bodies = rig.parts.bodies;
        let pelvis = bodies[Pelvis.index()];
        if pose == Pose::Crawl && intent.norm_squared() > 0. {
            self.facing = intent.normalize();
            let tangent = self.facing - contact.normal * self.facing.dot(&contact.normal);
            let body = &mut rig.world.bodies[pelvis];
            let relative = body.linvel() - contact.velocity;
            let planar = relative - contact.normal * relative.dot(&contact.normal);
            let impulse = (tangent * 0.82 - planar).cap_magnitude(1.0) * 170.0 * TICK_SECONDS;
            body.apply_impulse(impulse, true);
        }
        let (up, forward) = match pose {
            Pose::Sit => (
                (Vector::y() * 0.92 - self.facing * 0.38).normalize(),
                self.facing,
            ),
            Pose::LieBack => (-self.facing, Vector::y()),
            Pose::Crawl | Pose::FrontSlide => (self.facing, -Vector::y()),
        };
        for part in [Pelvis, Chest] {
            let body = &mut rig.world.bodies[bodies[part.index()]];
            let rotation = body.rotation();
            let error =
                (rotation * Vector::y()).cross(&up) + (rotation * -Vector::z()).cross(&forward);
            let torque = (error * 72. - body.angvel() * 7.).cap_magnitude(95.);
            body.apply_torque_impulse(torque * TICK_SECONDS, true);
        }

        let stride = if pose == Pose::Crawl && intent.norm_squared() > 0. {
            ((rig.parts.tick % 40) as f32 * std::f32::consts::TAU / 40.).sin() * 0.42
        } else {
            0.
        };
        for (i, joint) in rig.parts.definition.joints.iter().enumerate() {
            let child = joint.child;
            let left = matches!(child, LeftThigh | LeftShin | LeftUpperArm);
            let swing = if left { stride } else { -stride };
            let pitch = match child {
                LeftThigh | RightThigh if pose == Pose::Sit => 1.42,
                LeftShin | RightShin if pose == Pose::Sit => -0.32,
                LeftUpperArm | RightUpperArm if pose == Pose::FrontSlide => 2.2,
                LeftUpperArm | RightUpperArm if pose == Pose::Crawl => 1.85 + swing,
                LeftThigh | RightThigh => 0.08 - swing,
                LeftShin | RightShin => -0.1 - swing.abs(),
                Chest | Head | RightUpperArm | LeftUpperArm => 0.,
                _ => continue,
            };
            let [min, max] = joint.angular_limits[0];
            targets[i] = Rotation::from_euler_angles(pitch.clamp(min, max), 0., 0.);
            let m = motors.joints.iter_mut().find(|m| m.child == child).unwrap();
            m.stiffness_nm_per_rad = 105.;
            m.damping_nm_s_per_rad = 7.;
            m.max_torque_nm = 38.;
        }
    }
}
