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
    slide: SlideRules,
}

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DropRules {
    hold_ticks: u8,
    chord_slop_ticks: u8,
    retap_ticks: u8,
    charged_multiplier: f32,
    running_hold_ticks: u8,
    running_multiplier: f32,
    pub running_boost_m_s: f32,
    pub running_lift_m_s: f32,
    strike_ticks: u8,
    pub recovery_ticks: u8,
    extra_stamina: f32,
    leg_pitch: [f32; 3],
    pub forward_boost_m_s: f32,
    pub acceleration_m_s: f32,
    slide_landing_m_s: f32,
    flip_hold_ticks: u8,
    pub flip_pitch_rad_s: f32,
    advancing_flip_multiplier: f32,
    pub lean_rad_s: f32,
    pub landing_impulse_n_s: f32,
    pub miss_damage_per_n_s: f32,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SlideRules {
    hold_ticks: u8,
    duration_ticks: u8,
    minimum_speed_m_s: f32,
    leg_pitch: [f32; 3],
}

/// Track the two taps separately because a network frame may group both edges of each button.
#[derive(Default)]
struct Tap {
    down: Option<u64>,
    previous: Option<(u64, u64)>,
}

impl Tap {
    fn input(&mut self, held: bool, tick: u64, window: u64) {
        if held {
            self.down.get_or_insert(tick);
        } else if let Some(start) = self.down.take() {
            self.previous = (tick - start <= window).then_some((start, tick));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DiveKind {
    Normal,
    Charged,
    Running,
    DropSlide,
    Flip { advancing: bool },
}

impl DiveKind {
    fn multiplier(self, rules: DropRules) -> f32 {
        match self {
            Self::Normal | Self::DropSlide | Self::Flip { advancing: false } => 1.,
            Self::Flip { advancing: true } => rules.advancing_flip_multiplier,
            Self::Charged => rules.charged_multiplier,
            Self::Running => rules.running_multiplier,
        }
    }
}

struct Dive {
    age: u8,
    attack: u64,
    hit: bool,
    kind: DiveKind,
    launch_heading: Option<Vector<Real>>,
    can_accelerate: bool,
    boost_requested: bool,
}

pub(super) struct Kick {
    rules: Rules,
    held: bool,
    pending: bool,
    age: u8,
    left: bool,
    attack: u64,
    charge: u8,
    slide_left: u8,
    slide_attack: Option<u64>,
    winding_run: bool,
    flip_buffer: u8,
    spent_jump: bool,
    dive: Option<Dive>,
    kick_tap: Tap,
    jump_tap: Tap,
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
        if !(2..=rules.chamber_ticks).contains(&rules.slide.hold_ticks)
            || !(1..=90).contains(&rules.slide.duration_ticks)
            || !(0.5..=6.).contains(&rules.slide.minimum_speed_m_s)
            || !rules
                .slide
                .leg_pitch
                .into_iter()
                .all(|a| (-2.4..=1.5).contains(&a))
        {
            return Err(CharacterError::Invalid("invalid slide settings"));
        }
        let d = rules.drop;
        if !(2..=rules.chamber_ticks).contains(&d.hold_ticks)
            || !(1..=6).contains(&d.chord_slop_ticks)
            || !(d.chord_slop_ticks..=20).contains(&d.retap_ticks)
            || !(1.0..=2.0).contains(&d.charged_multiplier)
            || !(30..=90).contains(&d.running_hold_ticks)
            || !(d.charged_multiplier..=3.0).contains(&d.running_multiplier)
            || !(0.1..=5.).contains(&d.running_boost_m_s)
            || !(0.1..=4.5).contains(&d.running_lift_m_s)
            || !(1..=90).contains(&d.strike_ticks)
            || !(1..=90).contains(&d.recovery_ticks)
            || !(0.0..=100.).contains(&d.extra_stamina)
            || !(0.0..=3.).contains(&d.forward_boost_m_s)
            || !(0.1..=5.).contains(&d.acceleration_m_s)
            || !(0.5..=8.).contains(&d.slide_landing_m_s)
            || !(20..=45).contains(&d.flip_hold_ticks)
            || !(6.0..=18.).contains(&d.flip_pitch_rad_s)
            || !(0.2..=1.).contains(&d.advancing_flip_multiplier)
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
            slide_left: 0,
            slide_attack: None,
            winding_run: false,
            flip_buffer: 0,
            spent_jump: false,
            dive: None,
            kick_tap: Tap::default(),
            jump_tap: Tap::default(),
        })
    }

    fn duration(&self) -> u8 {
        self.rules.chamber_ticks + self.rules.extend_ticks + self.rules.recovery_ticks
    }

    pub fn jump_input(&mut self, held: bool, tick: u64) {
        if !held {
            self.release_drop_slide();
        }
        self.jump_tap
            .input(held, tick, self.rules.drop.retap_ticks.into());
    }

    fn release_drop_slide(&mut self) {
        if self.slide_attack.take().is_some() {
            self.slide_left = 0;
        }
        if let Some(dive) = self.dive.as_mut().filter(|d| d.kind == DiveKind::DropSlide) {
            dive.kind = DiveKind::Normal;
        }
    }

    pub fn prepare_flip(&mut self) {
        if self.held && self.charge >= self.rules.drop.flip_hold_ticks && self.dive.is_none() {
            // Allow the jump impulse to lift the soles clear of the contact manifold.
            self.flip_buffer = self.rules.chamber_ticks;
        }
    }

    pub fn clear_jump(&mut self) {
        self.flip_buffer = 0;
        self.release_drop_slide();
        self.jump_tap = Tap::default();
    }

    fn retap_kind(&self) -> Option<DiveKind> {
        let (k, j) = (self.kick_tap.down?, self.jump_tap.down?);
        let ((k0, ku), (j0, ju)) = (self.kick_tap.previous?, self.jump_tap.previous?);
        let slop = u64::from(self.rules.drop.chord_slop_ticks);
        let window = u64::from(self.rules.drop.retap_ticks);
        if k.abs_diff(j) > slop || k.min(j) < ku.max(ju) {
            return None;
        }
        // Same-tick edges can be batched by button online. Only a later,
        // separate kick tap distinguishes the slide from the charged chord.
        if k0 > j0
            && k0 >= ju
            && k.max(j) - j0 <= self.rules.drop.strike_ticks.into()
            && k.max(j) - k0 <= window
        {
            Some(DiveKind::DropSlide)
        } else if k0.abs_diff(j0) <= slop && k.max(j) - k0.min(j0) <= window {
            Some(DiveKind::Charged)
        } else {
            None
        }
    }

    pub fn input(&mut self, held: bool, tick: u64) {
        self.kick_tap
            .input(held, tick, self.rules.drop.retap_ticks.into());
        self.pending |= held && !self.held && self.age == 0 && self.dive.is_none();
        self.held = held;
        if !held {
            self.release_drop_slide();
            self.flip_buffer = 0;
            self.winding_run = false;
            self.slide_left = 0;
            self.charge = 0;
        }
    }

    pub fn clear(&mut self) {
        self.clear_acceleration();
        self.kick_tap = Tap::default();
        self.clear_jump();
        self.winding_run = false;
        self.slide_left = 0;
        self.held = false;
        self.charge = 0;
        self.pending = false;
    }

    pub fn cancel(&mut self) {
        self.clear();
        self.age = 0;
        self.dive = None;
        self.spent_jump = false;
    }

    fn leg(&self) -> [BodyPart; 3] {
        use BodyPart::*;
        if self.left {
            [LeftThigh, LeftShin, LeftFoot]
        } else {
            [RightThigh, RightShin, RightFoot]
        }
    }

    pub fn sliding(&self) -> bool {
        self.slide_left > 0
    }

    pub fn try_slide(
        &mut self,
        walking: &super::walking_controller::WalkingController,
        velocity: Vector<Real>,
    ) {
        let rules = &self.rules.slide;
        let relative = velocity - Vector::from(walking.state.support_velocity);
        let speed = relative.dot(&walking.movement_intent());
        let planted = walking.state.feet.contains(&true);
        // The slide spends the approach speed. Allow the next planted foot to launch it.
        self.winding_run &= walking.running()
            && !walking.jumping()
            && self.charge < self.rules.drop.running_hold_ticks + 6;
        if self.held
            && self.age > 0
            && self.age <= self.rules.chamber_ticks
            && self.charge >= rules.hold_ticks - 1
            && walking.running()
            && !walking.jumping()
            && planted
            && speed >= rules.minimum_speed_m_s
        {
            self.slide_attack = None;
            self.winding_run = true;
            self.slide_left = rules.duration_ticks;
            self.age = self.rules.chamber_ticks + self.rules.extend_ticks + 1;
        }
    }

    pub fn drop_attack(&self) -> Option<(u64, f32)> {
        self.dive
            .as_ref()
            .filter(|d| d.age <= self.rules.drop.strike_ticks)
            .map(|d| (d.attack, d.kind.multiplier(self.rules.drop)))
            .or_else(|| {
                self.slide_attack
                    .filter(|_| self.sliding())
                    .map(|id| (id, 1.))
            })
    }

    pub fn drop_rules(&self) -> Option<DropRules> {
        self.dive.as_ref().map(|_| self.rules.drop)
    }

    pub fn running_dive(&self) -> bool {
        self.dive
            .as_ref()
            .is_some_and(|d| d.kind == DiveKind::Running)
    }

    pub fn flipping(&self) -> bool {
        self.dive
            .as_ref()
            .is_some_and(|d| matches!(d.kind, DiveKind::Flip { .. }))
    }

    pub fn flip_strike_direction(&self) -> Option<Vector<Real>> {
        let dive = self.dive.as_ref().filter(|_| self.flipping())?;
        Some((dive.launch_heading? + Vector::y() * 2.).normalize())
    }

    pub fn launching(&self) -> bool {
        self.dive.as_ref().is_some_and(|d| d.age == 1)
    }

    pub fn set_launch_heading(&mut self, heading: Vector<Real>, movement: Vector<Real>) {
        if let Some(dive) = &mut self.dive {
            // The torso rotates feet-first during flight, so retain the takeoff direction.
            dive.launch_heading = Some(heading);
            if let DiveKind::Flip { advancing } = &mut dive.kind {
                *advancing = heading.dot(&movement) > 0.25;
            }
        }
    }

    pub fn request_acceleration(&mut self) {
        if let Some(dive) = &mut self.dive {
            dive.boost_requested = dive.age <= self.rules.drop.strike_ticks && !dive.hit;
        }
    }

    pub fn clear_acceleration(&mut self) {
        if let Some(dive) = &mut self.dive {
            dive.boost_requested = false;
        }
    }

    pub fn take_acceleration(&mut self) -> Option<Vector<Real>> {
        let dive = self.dive.as_mut()?;
        if std::mem::take(&mut dive.boost_requested) && std::mem::take(&mut dive.can_accelerate) {
            return dive
                .launch_heading
                .map(|v| v * self.rules.drop.acceleration_m_s);
        }
        None
    }

    pub fn start_landing_slide(&mut self) -> Option<Vector<Real>> {
        let dive = self.dive.as_ref()?;
        if dive.kind != DiveKind::DropSlide || !self.held || self.jump_tap.down.is_none() {
            return None;
        }
        let heading = dive.launch_heading?;
        self.slide_attack = Some(dive.attack);
        self.slide_left = self.rules.slide.duration_ticks;
        self.age = self.rules.chamber_ticks + self.rules.extend_ticks;
        self.dive = None;
        Some(heading * self.rules.drop.slide_landing_m_s)
    }

    /// A missed landing opens recovery even when the collision was too gentle to cost health.
    pub fn land_or_hit(&mut self, landed: bool, impulse: f32, hit: bool) -> Option<f32> {
        let dive = self.dive.as_mut()?;
        dive.hit |= hit;
        if !landed {
            return None;
        }
        let missed = !dive.hit;
        let multiplier = dive.kind.multiplier(self.rules.drop);
        self.dive = None;
        self.age = self.rules.chamber_ticks + self.rules.extend_ticks;
        missed.then(|| {
            ((impulse - self.rules.drop.landing_impulse_n_s)
                * self.rules.drop.miss_damage_per_n_s
                * multiplier)
                .clamp(0., 50.)
        })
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
        let flip = airborne && self.flip_buffer > 0;
        self.flip_buffer = self.flip_buffer.saturating_sub(1);
        let retap = (self.charge >= drop.hold_ticks)
            .then(|| self.retap_kind())
            .flatten();
        // A stride can briefly leave both feet unsupported. Launch from the next
        // foot plant after the windup, while the original run and kick are still held.
        let running =
            self.winding_run && self.charge >= drop.running_hold_ticks && feet.contains(&true);
        let air_kick = airborne
            && self.charge == drop.hold_ticks
            && self.age > 0
            && (self.age <= self.rules.chamber_ticks || retap.is_some());
        if let Some(d) = &mut self.dive {
            if let Some(kind) =
                retap.filter(|_| !d.hit && d.age <= drop.retap_ticks && d.kind == DiveKind::Normal)
            {
                d.kind = kind;
            }
            d.age = d.age.saturating_add(1);
        } else if (flip || running || air_kick)
            && !self.spent_jump
            && *stamina >= drop.extra_stamina
        {
            *stamina -= drop.extra_stamina;
            self.spent_jump = true;
            self.winding_run = false;
            self.slide_left = 0;
            if flip {
                // The priming stomp may have already hit. The jumping counter is a new strike.
                self.attack = hands.allocate_attack();
                self.flip_buffer = 0;
            }
            self.dive = Some(Dive {
                age: 1,
                attack: self.attack,
                hit: false,
                launch_heading: None,
                can_accelerate: true,
                boost_requested: false,
                kind: if flip {
                    DiveKind::Flip { advancing: false }
                } else if running {
                    DiveKind::Running
                } else {
                    retap.unwrap_or(DiveKind::Normal)
                },
            });
            self.age = 0;
        }
        if self.dive.is_some() || self.sliding() {
            let pitch = if self.sliding() {
                self.slide_left -= 1;
                self.rules.slide.leg_pitch
            } else {
                drop.leg_pitch
            };
            for leg in [
                [BodyPart::LeftThigh, BodyPart::LeftShin, BodyPart::LeftFoot],
                [
                    BodyPart::RightThigh,
                    BodyPart::RightShin,
                    BodyPart::RightFoot,
                ],
            ] {
                self.pose_leg(leg, pitch, 1., definition, motors, targets);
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
