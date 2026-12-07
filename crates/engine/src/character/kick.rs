use super::{BodyPart, CharacterDefinition, CharacterError, MotorConfig};
use crate::combat::Hands;
use rapier3d::prelude::*;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Rules {
    chamber_ticks: u8,
    extend_ticks: u8,
    recovery_ticks: u8,
    chamber_pitch: [f32; 3],
    extend_pitch: [f32; 3],
    stiffness: f32,
    damping: f32,
    torque_caps_nm: [f32; 3],
    stamina_cost: f32,
}

pub(super) struct Kick {
    rules: Rules,
    held: bool,
    pending: bool,
    age: u8,
    left: bool,
    attack: u64,
}

impl Kick {
    pub fn new() -> Result<Self, CharacterError> {
        let rules: Rules = serde_json::from_str(include_str!("../../../../config/kick.json"))?;
        if ![
            rules.chamber_ticks,
            rules.extend_ticks,
            rules.recovery_ticks,
        ]
        .into_iter()
        .all(|n| (1..=60).contains(&n))
            || !rules
                .chamber_pitch
                .into_iter()
                .chain(rules.extend_pitch)
                .all(|v| (-2.4..=1.5).contains(&v))
            || !rules
                .torque_caps_nm
                .into_iter()
                .all(|v| (0.0..=150.).contains(&v))
            || !(0.0..=600.).contains(&rules.stiffness)
            || !(0.0..=20.).contains(&rules.damping)
            || !(0.0..=100.).contains(&rules.stamina_cost)
        {
            return Err(CharacterError::Invalid("invalid kick timing or effort"));
        }
        Ok(Self {
            rules,
            held: false,
            pending: false,
            age: 0,
            left: false,
            attack: 0,
        })
    }

    fn duration(&self) -> u8 {
        self.rules.chamber_ticks + self.rules.extend_ticks + self.rules.recovery_ticks
    }

    pub fn input(&mut self, held: bool) {
        self.pending |= held && !self.held && self.age == 0;
        self.held = held;
    }

    pub fn clear(&mut self) {
        self.held = false;
        self.pending = false;
    }

    pub fn cancel(&mut self) {
        self.clear();
        self.age = 0;
    }

    fn leg(&self) -> [BodyPart; 3] {
        use BodyPart::*;
        if self.left {
            [LeftThigh, LeftShin, LeftFoot]
        } else {
            [RightThigh, RightShin, RightFoot]
        }
    }

    pub fn strike(&self) -> Option<(BodyPart, u64, f32)> {
        (self.age > self.rules.chamber_ticks
            && self.age <= self.rules.chamber_ticks + self.rules.extend_ticks)
            .then(|| (self.leg()[2], self.attack, 1.))
    }

    pub fn drive(
        &mut self,
        definition: &CharacterDefinition,
        motors: &mut MotorConfig,
        targets: &mut [Rotation<Real>; 14],
        feet: [bool; 2],
        stamina: &mut f32,
        hands: &mut Hands,
    ) {
        if std::mem::take(&mut self.pending) && *stamina >= self.rules.stamina_cost {
            *stamina -= self.rules.stamina_cost;
            self.attack = hands.allocate_attack();
            // Preserve single-foot support. On even footing alternate legs between taps.
            self.left = if feet[0] == feet[1] {
                !self.left
            } else {
                !feet[0]
            };
            self.age = 1;
        } else if self.age > 0 && self.age < self.duration() {
            self.age += 1;
        } else {
            self.age = 0;
            return;
        }
        let strength =
            (f32::from(self.duration() - self.age) / f32::from(self.rules.recovery_ticks)).min(1.);
        let angles = if self.age <= self.rules.chamber_ticks {
            self.rules.chamber_pitch
        } else {
            self.rules.extend_pitch
        };
        for ((part, pitch), cap) in self
            .leg()
            .into_iter()
            .zip(angles)
            .zip(self.rules.torque_caps_nm)
        {
            let index = definition
                .joints
                .iter()
                .position(|j| j.child == part)
                .expect("leg joint");
            let [lo, hi] = definition.joints[index].angular_limits[0];
            let pose = Rotation::from_euler_angles(f32::clamp(pitch, lo, hi), 0., 0.);
            targets[index] = targets[index].slerp(&pose, strength);
            let motor = motors
                .joints
                .iter_mut()
                .find(|m| m.child == part)
                .expect("leg motor");
            motor.stiffness_nm_per_rad +=
                strength * (self.rules.stiffness - motor.stiffness_nm_per_rad);
            motor.damping_nm_s_per_rad +=
                strength * (self.rules.damping - motor.damping_nm_s_per_rad);
            motor.max_torque_nm += strength * (cap - motor.max_torque_nm);
        }
    }
}
