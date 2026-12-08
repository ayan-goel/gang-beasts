use super::{
    BalanceConfig, BodyPart, CharacterDefinition, CharacterError, FighterId, LocomotionConfig,
    MotorConfig,
    balance::{BalanceController, BalanceState},
    fighter_control::MotorPresets,
    implicit_motor,
    rig::insert_oriented_rig,
    rig_frame::{RigFrame, RigParts},
    walking_controller::WalkingController,
};
use crate::{Hand, PhysicsConfig, combat::Hands, physics::PhysicsWorld};
use rapier3d::prelude::*;

pub(super) enum Control<'a> {
    Active {
        posture: Option<super::ground_posture::Pose>,
        pulling: bool,
        braced_feet: [bool; 2],
        stamina: &'a mut f32,
        lifting: bool,
        attached: [bool; 2],
        arena: Option<&'a crate::arena::Skyline>,
    },
    Incapacitated {
        effort: f32,
        /// Whether to hold the small crumple tuck; a carried body goes limp.
        crumple: bool,
    },
}

pub(super) struct Fighter {
    pub bodies: [RigidBodyHandle; 15],
    joints: [ImpulseJointHandle; 14],
    pub hands: Hands,
    pub aim: [Option<super::punch_aim::Aim>; 2],
    pub last_hit: [[u64; FighterId::ALL.len()]; crate::StrikeSource::ALL.len()],
    pub kick: super::kick::Kick,
    pub headbutt: super::headbutt::Headbutt,
    pub posture: super::ground_posture::GroundPosture,
    pub walking: WalkingController,
    motors: MotorConfig,
    balance: BalanceController,
}

impl Fighter {
    pub fn other_limb(
        fighters: &[Self],
        owner: FighterId,
        body: RigidBodyHandle,
    ) -> Option<(FighterId, BodyPart)> {
        FighterId::ALL
            .iter()
            .copied()
            .zip(fighters)
            .filter(|(id, _)| *id != owner)
            .find_map(|(id, fighter)| {
                fighter
                    .bodies
                    .iter()
                    .position(|&handle| handle == body)
                    .map(|index| (id, BodyPart::ALL[index]))
            })
    }

    pub fn spawn(
        world: &mut PhysicsWorld,
        definition: &CharacterDefinition,
        position: [f32; 3],
        heading: Rotation<Real>,
    ) -> Result<Self, CharacterError> {
        let (bodies, joints) = insert_oriented_rig(world, definition, position, heading);
        Ok(Self {
            bodies,
            joints,
            hands: Hands::new()?,
            aim: [None; 2],
            kick: super::kick::Kick::new()?,
            headbutt: super::headbutt::Headbutt::new()?,
            last_hit: Default::default(),
            posture: Default::default(),
            walking: WalkingController::new(LocomotionConfig::bundled()?),
            motors: MotorConfig::standing()?,
            balance: BalanceController {
                config: BalanceConfig::bundled()?,
                state: BalanceState::default(),
            },
        })
    }
    pub fn parts<'a>(
        &self,
        definition: &'a CharacterDefinition,
        physics: &'a PhysicsConfig,
        tick: u64,
    ) -> RigParts<'a> {
        RigParts {
            bodies: self.bodies,
            joints: self.joints,
            definition,
            physics,
            tick,
        }
    }
    pub fn prepare(
        &mut self,
        world: &mut PhysicsWorld,
        definition: &CharacterDefinition,
        physics: &PhysicsConfig,
        tick: u64,
        presets: &MotorPresets,
        control: Control<'_>,
    ) {
        let tone = &presets.tone;
        let mut rig = RigFrame {
            parts: self.parts(definition, physics, tick),
            world,
        };
        let (pulling, lifting, attached, arena, stamina, braced_feet, posture) = match control {
            Control::Active {
                posture,
                pulling,
                braced_feet,
                lifting,
                attached,
                arena,
                stamina,
            } => (
                pulling,
                lifting,
                attached,
                arena,
                stamina,
                braced_feet,
                posture,
            ),
            Control::Incapacitated { effort, crumple } => {
                // Only internal pose motors wake during the ramp. Ground assistance
                // and player actions resume after the timed transition completes.
                // A knocked-out body keeps a small share of torque toward the
                // tucked pose so it crumples into a heap instead of splaying; the
                // wake ramp then raises it from that floor.
                // A carried body goes fully limp: holding the tuck stiffened it
                // against the lift and the lifter could not raise it overhead.
                self.posture = Default::default();
                let effort = if crumple {
                    effort.max(tone.knockout_effort)
                } else {
                    effort
                };
                presets.blend(&mut self.motors, 0.);
                for motor in &mut self.motors.joints {
                    motor.max_torque_nm *= effort;
                }
                let targets = super::recovery::tuck_targets(rig.read(), effort)
                    .map(|[x, y, z]| Rotation::from_euler_angles(x, y, z));
                implicit_motor::configure(&mut rig, &self.motors, &targets, effort > 0.);
                return;
            }
        };
        let was_posing = self.posture.active();
        let contact = self
            .posture
            .update(posture, rig.read(), &self.walking, &self.balance.config);
        if was_posing && posture.is_none() && !pulling && !attached.contains(&true) {
            self.walking.stand_from_ground_pose();
        }
        let coasting = self.posture.active() || self.kick.sliding();
        let mut targets = presets.prepare(
            &mut rig,
            &mut self.motors,
            &mut self.walking,
            &mut self.hands,
            true,
            coasting,
        );
        // Only on the ground and outside get-ups: hanging, climbing, mid-air
        // reaches and the scripted get-up were tuned around loose arms.
        if self.walking.state.feet.contains(&true) && self.walking.state.recovery_strength == 0. {
            self.apply_tone(tone);
        }
        if self.hands.stoop {
            // Bend forward at the waist so the lowered arms reach the floor.
            let index = definition
                .joints
                .iter()
                .position(|j| j.child == super::BodyPart::Chest)
                .expect("waist joint");
            let [min, max] = definition.joints[index].angular_limits[0];
            let pitch = self.hands.tuning.stoop.chest_pitch_rad.clamp(min, max);
            targets[index] = Rotation::from_euler_angles(pitch, 0., 0.);
        }
        for hand in [Hand::Left, Hand::Right] {
            let weight = self.hands.aim_weight(hand);
            if weight == 0. {
                self.aim[hand as usize] = None;
            } else if let Some(aim) = self.aim[hand as usize] {
                aim.steer(
                    definition,
                    hand,
                    weight,
                    &mut self.walking.state.targets,
                    &mut targets,
                );
            }
        }
        if !pulling
            && (self.walking.state.recovery_strength == 0. || self.kick.drop_rules().is_some())
        {
            self.kick.try_slide(
                &self.walking,
                *rig.world.bodies[self.bodies[BodyPart::Pelvis.index()]].linvel(),
            );
            self.kick.drive(
                definition,
                &mut self.motors,
                &mut targets,
                &self.walking,
                stamina,
                &mut self.hands,
            );
        } else {
            self.kick.cancel();
        }
        if (self.walking.state.recovery_strength == 0. || self.headbutt.diving()) && !pulling {
            self.headbutt.drive(
                rig.read(),
                &mut self.motors,
                &mut targets,
                stamina,
                &mut self.hands,
                &self.walking,
            );
        } else {
            self.headbutt.cancel();
        }
        if let Some(map) = arena {
            super::ledge_reach::aim(&mut rig, map, &self.hands, attached, &mut self.motors);
            super::prop_reach::aim(rig.read(), map, &self.hands, &mut targets);
        }
        if lifting {
            // A free-hand punch and a get-up still own their arm motors while Lift is held.
            let raise = [Hand::Left, Hand::Right].map(|hand| {
                attached[hand as usize]
                    || (!attached.contains(&true)
                        && self.walking.state.recovery_strength == 0.
                        && self.hands.state(hand).phase == crate::HandPhase::Idle)
            });
            super::lifting::apply(
                &mut rig,
                &self.hands.tuning,
                raise,
                attached,
                &self.balance.config,
                &mut self.motors,
                &mut targets,
            );
        }
        if self.walking.crouching_tiger {
            for (index, joint) in definition.joints.iter().enumerate() {
                let pitch: f32 = match joint.child {
                    BodyPart::Chest => 0.45,
                    BodyPart::Head => -0.14,
                    BodyPart::LeftThigh | BodyPart::RightThigh => 0.95,
                    BodyPart::LeftShin | BodyPart::RightShin => -1.6,
                    _ => continue,
                };
                let [min, max] = joint.angular_limits[0];
                targets[index] = Rotation::from_euler_angles(pitch.clamp(min, max), 0., 0.);
            }
        }
        if pulling {
            let bracing = [Hand::Left, Hand::Right].map(|h| {
                attached[h as usize]
                    || matches!(
                        self.hands.state(h).phase,
                        crate::HandPhase::Reach | crate::HandPhase::Idle
                    )
            });
            super::mantle_drive::tuck(definition, &mut targets, bracing, braced_feet);
        }
        self.posture.drive(
            &mut rig,
            &mut self.motors,
            &mut targets,
            self.walking.movement_intent(),
            contact,
        );
        implicit_motor::drive(
            &mut rig,
            &self.motors,
            &targets,
            (!self.kick.sliding() && !self.posture.active()).then_some(&mut self.balance),
            true,
        );
    }
    /// Raise idle neck and arm joints to the duel's tone floor. Joints driven by
    /// a strike, reach or lift already carry their own stronger settings.
    fn apply_tone(&mut self, tone: &crate::combat::combat_tuning::ToneTuning) {
        use super::BodyPart::*;
        let idle = |hand: Hand| self.hands.state(hand).phase == crate::HandPhase::Idle;
        let floors = [
            (Head, tone.neck, true),
            (LeftUpperArm, tone.upper_arm, idle(Hand::Left)),
            (LeftForearm, tone.forearm, idle(Hand::Left)),
            (RightUpperArm, tone.upper_arm, idle(Hand::Right)),
            (RightForearm, tone.forearm, idle(Hand::Right)),
        ];
        for (part, [k, d, cap], applies) in floors {
            if !applies {
                continue;
            }
            if let Some(motor) = self.motors.joints.iter_mut().find(|m| m.child == part) {
                motor.stiffness_nm_per_rad = motor.stiffness_nm_per_rad.max(k);
                motor.damping_nm_s_per_rad = motor.damping_nm_s_per_rad.max(d);
                motor.max_torque_nm = motor.max_torque_nm.max(cap);
            }
        }
    }

    pub fn incoming_damage_scale(&self, world: &PhysicsWorld, hanging: bool) -> f32 {
        // A diving fighter is already airborne. Apply the strongest exposure once.
        if self.headbutt.diving() || self.kick.drop_rules().is_some() {
            return 1.6;
        }
        if !self.walking.state.feet.contains(&true)
            && !hanging
            && super::ground_posture::GroundPosture::stage_contact(
                world,
                &self.bodies,
                &self.balance.config,
            )
            .is_none()
        {
            return 1.2;
        }
        if self.headbutt.strike().is_some()
            || self.kick.strike().is_some()
            || self.kick.drop_attack().is_some()
            || [Hand::Left, Hand::Right]
                .into_iter()
                .any(|hand| self.hands.state(hand).phase == crate::HandPhase::Strike)
        {
            return 1.15;
        }
        1.
    }

    pub fn has_stage_footing(&self, world: &PhysicsWorld) -> bool {
        super::support::stage_footing(world, &self.bodies, &self.balance.config)
    }

    pub fn weight_on(&self, world: &PhysicsWorld, surface: RigidBodyHandle) -> bool {
        use super::BodyPart::*;
        [
            Pelvis, Chest, LeftThigh, RightThigh, LeftShin, RightShin, LeftFoot, RightFoot,
        ]
        .into_iter()
        .any(|part| {
            super::support::foot_support(
                world,
                self.bodies[part.index()],
                &self.bodies,
                &self.balance.config,
            )
            .is_some_and(|s| s.body == Some(surface))
        })
    }
    pub fn hand_collider(&self, world: &PhysicsWorld, side: Hand) -> ColliderHandle {
        world.bodies[self.bodies[side.body().index()]].colliders()[0]
    }
}
