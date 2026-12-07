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
    drop: DropRules,
}

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DropRules {
    hold_ticks: u8,
    strike_ticks: u8,
    pub recovery_ticks: u8,
    extra_stamina: f32,
    leg_pitch: [f32; 3],
    pub forward_boost_m_s: f32,
    pub lean_rad_s: f32,
    pub landing_impulse_n_s: f32,
    pub miss_damage_per_n_s: f32,
}

struct Dive {
    age: u8,
    attack: u64,
    hit: bool,
}

pub(super) struct Kick {
    rules: Rules,
    held: bool,
    pending: bool,
    age: u8,
    left: bool,
    attack: u64,
    charge: u8,
    spent_jump: bool,
    dive: Option<Dive>,
    pub miss_damage: f32,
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
        let d = rules.drop;
        if !(2..=rules.chamber_ticks).contains(&d.hold_ticks)
            || !(1..=90).contains(&d.strike_ticks)
            || !(1..=90).contains(&d.recovery_ticks)
            || !(0.0..=100.).contains(&d.extra_stamina)
            || !(0.0..=3.).contains(&d.forward_boost_m_s)
            || !(0.0..=10.).contains(&d.lean_rad_s)
            || !(1.0..=100.).contains(&d.landing_impulse_n_s)
            || !(0.0..=2.).contains(&d.miss_damage_per_n_s)
            || !d.leg_pitch.into_iter().all(|a| (-2.4..=1.5).contains(&a))
        {
            return Err(CharacterError::Invalid("invalid dropkick settings"));
        }
        Ok(Self {
            rules,
            held: false,
            pending: false,
            age: 0,
            left: false,
            attack: 0,
            charge: 0,
            spent_jump: false,
            dive: None,
            miss_damage: 0.,
        })
    }

    fn duration(&self) -> u8 {
        self.rules.chamber_ticks + self.rules.extend_ticks + self.rules.recovery_ticks
    }

    pub fn input(&mut self, held: bool) {
        self.pending |= held && !self.held && self.age == 0 && self.dive.is_none();
        self.held = held;
        if !held {
            self.charge = 0;
        }
    }

    pub fn clear(&mut self) {
        self.held = false;
        self.charge = 0;
        self.pending = false;
    }

    pub fn cancel(&mut self) {
        self.clear();
        self.age = 0;
        self.dive = None;
        self.spent_jump = false;
        self.miss_damage = 0.;
    }

    fn leg(&self) -> [BodyPart; 3] {
        use BodyPart::*;
        if self.left {
            [LeftThigh, LeftShin, LeftFoot]
        } else {
            [RightThigh, RightShin, RightFoot]
        }
    }

    pub fn drop_attack(&self) -> Option<u64> {
        self.dive
            .as_ref()
            .filter(|d| d.age <= self.rules.drop.strike_ticks)
            .map(|d| d.attack)
    }

    pub fn drop_rules(&self) -> Option<DropRules> {
        self.dive.as_ref().map(|_| self.rules.drop)
    }

    pub fn launching(&self) -> bool {
        self.dive.as_ref().is_some_and(|d| d.age == 1)
    }

    pub fn land_or_hit(&mut self, landed: bool, impulse: f32, hit: bool) -> bool {
        if let Some(dive) = &mut self.dive {
            dive.hit |= hit;
            if landed {
                if !dive.hit {
                    self.miss_damage = ((impulse - self.rules.drop.landing_impulse_n_s)
                        * self.rules.drop.miss_damage_per_n_s)
                        .clamp(0., 50.);
                }
                let missed = !dive.hit;
                self.dive = None;
                self.age = self.rules.chamber_ticks + self.rules.extend_ticks;
                return missed;
            }
        }
        false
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
        walking: &super::walking_controller::WalkingController,
        stamina: &mut f32,
        hands: &mut Hands,
    ) {
        let feet = walking.state.feet;
        let airborne = walking.jumping();
        if !airborne && self.dive.is_none() {
            self.spent_jump = false;
        }
        if self.held {
            self.charge = self.charge.saturating_add(1);
        }
        let drop = self.rules.drop;
        if let Some(d) = &mut self.dive {
            d.age = d.age.saturating_add(1);
        } else if airborne
            && self.charge == drop.hold_ticks
            && self.age > 0
            && self.age <= self.rules.chamber_ticks
            && !self.spent_jump
            && *stamina >= drop.extra_stamina
        {
            // The ordinary kick has already paid for its chamber. Upgrade that attack once per takeoff.
            *stamina -= drop.extra_stamina;
            self.spent_jump = true;
            self.dive = Some(Dive {
                age: 1,
                attack: self.attack,
                hit: false,
            });
            self.age = 0;
        }
        if self.dive.is_some() {
            for leg in [
                [BodyPart::LeftThigh, BodyPart::LeftShin, BodyPart::LeftFoot],
                [
                    BodyPart::RightThigh,
                    BodyPart::RightShin,
                    BodyPart::RightFoot,
                ],
            ] {
                self.pose_leg(leg, drop.leg_pitch, 1., definition, motors, targets);
            }
            return;
        }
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
        self.pose_leg(self.leg(), angles, strength, definition, motors, targets);
    }

    fn pose_leg(
        &self,
        leg: [BodyPart; 3],
        angles: [f32; 3],
        strength: f32,
        definition: &CharacterDefinition,
        motors: &mut MotorConfig,
        targets: &mut [Rotation<Real>; 14],
    ) {
        for ((part, pitch), cap) in leg.into_iter().zip(angles).zip(self.rules.torque_caps_nm) {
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
