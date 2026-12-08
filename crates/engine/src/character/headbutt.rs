use super::walking_controller::WalkingController;
use super::{BodyPart, CharacterError, MotorConfig, rig_frame::ReadRig};
use crate::combat::Hands;
use rapier3d::prelude::*;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    windup_ticks: u8,
    strike_ticks: u8,
    recovery_ticks: u8,
    windup_pitch: [f32; 2],
    strike_pitch: [f32; 2],
    stiffness: [f32; 2],
    damping: [f32; 2],
    torque_cap_nm: [f32; 2],
    stamina_cost: f32,
    damage_scale: f32,
    charge_ticks: u8,
    charged_pitch: [f32; 2],
    charged_multiplier: f32,
    dive_strike_ticks: u8,
    dive_pitch_rad_s: f32,
    flop_pitch_rad_s: f32,
    flop_forward_m_s: f32,
    dive_landing_impulse_n_s: f32,
    miss_damage_per_n_s: f32,
    dive_multiplier: f32,
    /// Forward trunk velocity sought during the first strike ticks. Neck and
    /// chest pitch alone moved the head about 10 cm, so a headbutt only reached
    /// an opponent already chest to chest.
    lunge_speed_m_s: f32,
    lunge_ticks: u8,
    lunge_impulse_cap_n_s: f32,
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum Footing {
    Standing,
    Jumping,
    Unsupported,
}

impl Footing {
    fn of(walking: &WalkingController) -> Self {
        if walking.jumping() {
            Self::Jumping
        } else if walking.state.feet.contains(&true) {
            Self::Standing
        } else {
            Self::Unsupported
        }
    }
}

#[derive(Copy, Clone)]
enum DiveKind {
    Running,
    Charged,
    BellyFlop,
}

#[derive(Copy, Clone)]
struct Dive {
    kind: DiveKind,
    heading: Vector<Real>,
}

pub(super) struct Headbutt {
    rules: Rules,
    held: bool,
    pending: bool,
    age: u8,
    followup_held_ticks: u8,
    followup: bool,
    charge: u8,
    dive: Option<Dive>,
    tap_footing: Footing,
    pub attack_id: u64,
}

impl Headbutt {
    pub fn new() -> Result<Self, CharacterError> {
        let rules: Rules = serde_json::from_str(include_str!("../../../../config/headbutt.json"))?;
        if ![rules.windup_ticks, rules.strike_ticks, rules.recovery_ticks]
            .into_iter()
            .all(|n| (1..=60).contains(&n))
            || !rules
                .windup_pitch
                .into_iter()
                .chain(rules.strike_pitch)
                .chain(rules.charged_pitch)
                .all(|n| (-0.5..=0.5).contains(&n))
            || !rules
                .stiffness
                .into_iter()
                .all(|n| (0.0..=600.).contains(&n))
            || !rules.damping.into_iter().all(|n| (0.0..=20.).contains(&n))
            || !rules
                .torque_cap_nm
                .into_iter()
                .all(|n| (0.0..=150.).contains(&n))
            || !(0.0..=100.).contains(&rules.stamina_cost)
            || !(0.01..=4.).contains(&rules.damage_scale)
            || !(1..=60).contains(&rules.charge_ticks)
            || !(1.0..=2.5).contains(&rules.charged_multiplier)
            || !(rules.strike_ticks..=60).contains(&rules.dive_strike_ticks)
            || !(0.1..=10.).contains(&rules.dive_pitch_rad_s)
            || !(0.1..=10.).contains(&rules.flop_pitch_rad_s)
            || !(0.0..=3.).contains(&rules.flop_forward_m_s)
            || !(1.0..=3.).contains(&rules.dive_multiplier)
            || !(1.0..=100.).contains(&rules.dive_landing_impulse_n_s)
            || !(0.0..=2.).contains(&rules.miss_damage_per_n_s)
            || !(0.0..=5.).contains(&rules.lunge_speed_m_s)
            || rules.lunge_ticks > rules.strike_ticks
            || !(0.0..=40.).contains(&rules.lunge_impulse_cap_n_s)
        {
            return Err(CharacterError::Invalid("invalid headbutt timing or effort"));
        }
        Ok(Self {
            rules,
            held: false,
            pending: false,
            age: 0,
            charge: 0,
            dive: None,
            tap_footing: Footing::Unsupported,
            followup_held_ticks: 0,
            followup: false,
            attack_id: 0,
        })
    }
    fn duration(&self) -> u8 {
        self.strike_end() + self.rules.recovery_ticks
    }
    fn strike_end(&self) -> u8 {
        self.rules.windup_ticks
            + if self.dive.is_some() {
                self.rules.dive_strike_ticks
            } else {
                self.rules.strike_ticks
            }
    }
    pub fn input(&mut self, down: bool, walking: &WalkingController) {
        if down && !self.held {
            if self.pending || (self.age > 0 && self.age <= self.rules.windup_ticks) {
                // The tap and second press can both arrive before the next physics tick.
                self.followup = self.dive.is_none()
                    && self.tap_footing != Footing::Unsupported
                    && self.tap_footing == Footing::of(walking);
            } else if self.dive.is_none() && (self.age == 0 || self.age == self.duration()) {
                self.tap_footing = Footing::of(walking);
                self.pending = true;
            }
        }
        self.held = down;
        if !down {
            self.followup = false;
            self.followup_held_ticks = 0;
        }
    }
    pub fn clear_input(&mut self) {
        self.held = false;
        self.followup = false;
        self.followup_held_ticks = 0;
        self.pending = false;
        // Cancelling a stored charge must not turn a disconnect into a release attack.
        if self.dive.take().is_some() || (self.charge > 0 && self.age == self.rules.windup_ticks) {
            self.age = self.rules.windup_ticks + self.rules.strike_ticks + 1;
            self.charge = 0;
        }
    }
    pub fn cancel(&mut self) {
        self.clear_input();
        self.age = 0;
        self.dive = None;
    }
    fn charge_fraction(&self) -> f32 {
        f32::from(self.charge) / f32::from(self.rules.charge_ticks)
    }
    fn multiplier(&self) -> f32 {
        match self.dive.map(|dive| dive.kind) {
            Some(DiveKind::BellyFlop) => 1.,
            Some(DiveKind::Charged) => self.rules.dive_multiplier * self.rules.charged_multiplier,
            Some(DiveKind::Running) => self.rules.dive_multiplier,
            None if self.charge == self.rules.charge_ticks => self.rules.charged_multiplier,
            None => 1.,
        }
    }
    pub fn strike(&self) -> Option<(u64, f32)> {
        (self.age > self.rules.windup_ticks && self.age <= self.strike_end())
            .then_some((self.attack_id, self.rules.damage_scale * self.multiplier()))
    }

    pub fn flop_heading(&self) -> Option<Vector<Real>> {
        self.dive
            .filter(|dive| matches!(dive.kind, DiveKind::BellyFlop))
            .map(|dive| dive.heading)
    }

    pub fn charging(&self) -> bool {
        self.followup
    }

    pub fn diving(&self) -> bool {
        self.dive.is_some()
    }

    pub fn landing_impulse(&self) -> f32 {
        self.rules.dive_landing_impulse_n_s
    }

    pub fn finish_dive(&mut self, hit: bool, head_impulse: f32) -> f32 {
        // Only a missed head-first dive puts the attacker's head at risk.
        let kind = self.dive.take().map(|dive| dive.kind);
        let damage = match kind {
            Some(DiveKind::Running | DiveKind::Charged) if !hit => ((head_impulse
                - self.rules.dive_landing_impulse_n_s)
                * self.rules.miss_damage_per_n_s)
                .clamp(0., 50.),
            _ => 0.,
        };
        self.age = self.strike_end() + 1;
        damage
    }

    pub fn dive_launch(&self) -> Option<(Vector<Real>, Vector<Real>)> {
        if self.age != self.rules.windup_ticks {
            return None;
        }
        let heading = self.dive?.heading;
        let (pitch, forward) = if self.flop_heading().is_some() {
            (self.rules.flop_pitch_rad_s, self.rules.flop_forward_m_s)
        } else {
            (self.rules.dive_pitch_rad_s, 0.)
        };
        Some((Vector::y().cross(&heading) * pitch, heading * forward))
    }

    /// `(speed, impulse cap)` while the lunge window of the strike is open.
    pub fn lunge(&self) -> Option<(f32, f32)> {
        let into = self.age.checked_sub(self.rules.windup_ticks)?;
        (into >= 1 && into <= self.rules.lunge_ticks).then_some((
            self.rules.lunge_speed_m_s * self.multiplier(),
            self.rules.lunge_impulse_cap_n_s * self.multiplier(),
        ))
    }

    pub fn drive(
        &mut self,
        rig: ReadRig<'_>,
        motors: &mut MotorConfig,
        targets: &mut [Rotation<Real>; 14],
        stamina: &mut f32,
        hands: &mut Hands,
        walking: &WalkingController,
    ) {
        if self.followup
            && self.age <= self.rules.windup_ticks
            && self.dive.is_none()
            && self.tap_footing != Footing::of(walking)
        {
            // Landing or losing support ends the charge that began in the other posture.
            self.followup = false;
            self.followup_held_ticks = 0;
            self.charge = 0;
        }
        if self.followup {
            self.followup_held_ticks = self.followup_held_ticks.saturating_add(1);
        }
        // Spend stamina when the solver accepts the tap so a canceled input costs nothing.
        if std::mem::take(&mut self.pending) && *stamina >= self.rules.stamina_cost {
            *stamina -= self.rules.stamina_cost;
            self.attack_id = hands.allocate_attack();
            self.charge = 0;
            self.dive = None;
            self.age = 1;
        } else if self.age == self.rules.windup_ticks
            && self.followup_held_ticks >= 2
            && self.charge < self.rules.charge_ticks
        {
            // Consecutive pressed-and-released taps cannot sustain the second hold.
            self.charge += 1;
        } else if self.age > 0 && self.age < self.duration() {
            self.age += 1;
        } else if self.diving() {
            // The strike window and pose have ended, but a long fall still has a landing.
            return;
        } else {
            self.age = 0;
            return;
        }
        if self.age == self.rules.windup_ticks && self.held {
            let facing = || {
                let chest = &rig.world.bodies[rig.parts.bodies[BodyPart::Chest.index()]];
                let forward = chest.rotation() * -Vector::z();
                vector![forward.x, 0., forward.z].try_normalize(1e-3)
            };
            if self.tap_footing == Footing::Jumping && self.charge == self.rules.charge_ticks {
                self.dive = facing().map(|heading| Dive {
                    kind: DiveKind::Charged,
                    heading,
                });
            } else if !self.followup && self.charge == 0 && walking.holding_jump_in_flight() {
                self.dive = match walking.run_takeoff_heading() {
                    Some(heading) => Some(Dive {
                        kind: DiveKind::Running,
                        heading,
                    }),
                    None => facing().map(|heading| Dive {
                        kind: DiveKind::BellyFlop,
                        heading,
                    }),
                };
            }
        }
        let definition = rig.parts.definition;
        let end = self.strike_end();
        let pitch = if self.age <= self.rules.windup_ticks {
            std::array::from_fn(|i| {
                self.rules.windup_pitch[i]
                    + (self.rules.charged_pitch[i] - self.rules.windup_pitch[i])
                        * self.charge_fraction()
            })
        } else {
            self.rules.strike_pitch
        };
        let strength = if self.age <= end {
            1.
        } else {
            f32::from(self.duration() - self.age) / f32::from(self.rules.recovery_ticks)
        };
        for (i, part) in [BodyPart::Head, BodyPart::Chest].into_iter().enumerate() {
            let index = definition
                .joints
                .iter()
                .position(|j| j.child == part)
                .expect("anatomical joint");
            let [min, max] = definition.joints[index].angular_limits[0];
            let target = Rotation::from_euler_angles(pitch[i].clamp(min, max), 0., 0.);
            targets[index] = targets[index].slerp(&target, strength);
            let motor = motors
                .joints
                .iter_mut()
                .find(|m| m.child == part)
                .expect("anatomical motor");
            motor.stiffness_nm_per_rad +=
                strength * (self.rules.stiffness[i] - motor.stiffness_nm_per_rad);
            motor.damping_nm_s_per_rad +=
                strength * (self.rules.damping[i] - motor.damping_nm_s_per_rad);
            motor.max_torque_nm += strength * (self.rules.torque_cap_nm[i] - motor.max_torque_nm);
        }
    }
}
