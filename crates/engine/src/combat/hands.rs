use super::HandTuning;
use crate::{BodyPart, CharacterError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Hand {
    Left,
    Right,
}

impl Hand {
    pub(crate) fn body(self) -> BodyPart {
        match self {
            Self::Left => BodyPart::LeftHand,
            Self::Right => BodyPart::RightHand,
        }
    }

    pub fn parts(self) -> [BodyPart; 2] {
        match self {
            Self::Left => [BodyPart::LeftUpperArm, BodyPart::LeftForearm],
            Self::Right => [BodyPart::RightUpperArm, BodyPart::RightForearm],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum HandPhase {
    #[default]
    Idle,
    WindUp,
    Strike,
    Recovery,
    Reach,
    Gripping,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HandState {
    pub phase: HandPhase,
    pub attack_id: u64,
}

#[derive(Default)]
struct Action {
    state: HandState,
    held: bool,
    pending: bool,
    age: u8,
    targeted: bool,
    punch_grab: bool,
}

pub(crate) struct Hands {
    actions: [Action; 2],
    next_id: u64,
    last_punch: [Option<u64>; 2],
    punch_strength: [f32; 2],
    pub tuning: HandTuning,
    /// Reaching down for an opponent on the floor; set by the duel each tick.
    pub stoop: bool,
}

impl Hands {
    pub fn new() -> Result<Self, CharacterError> {
        Ok(Self {
            actions: Default::default(),
            next_id: 1,
            last_punch: [None; 2],
            punch_strength: [1.; 2],
            tuning: HandTuning::bundled()?,
            stoop: false,
        })
    }
    pub fn pending(&self, hand: Hand) -> bool {
        self.actions[hand as usize].pending
    }
    pub fn aim_weight(&self, hand: Hand) -> f32 {
        let action = &self.actions[hand as usize];
        match action.state.phase {
            HandPhase::WindUp | HandPhase::Strike => 1.,
            HandPhase::Recovery => {
                f32::from(self.tuning.length() - action.age) / f32::from(self.tuning.recovery_ticks)
            }
            _ => 0.,
        }
    }
    /// Record whether the punch starting this tick has an opponent in reach.
    pub fn set_targeted(&mut self, hand: Hand, targeted: bool) {
        self.actions[hand as usize].targeted = targeted;
    }
    #[cfg(test)]
    pub fn targeted(&self, hand: Hand) -> bool {
        self.actions[hand as usize].targeted
    }
    /// Whether the hand's input is still held, which marks a grab attempt.
    pub fn held(&self, hand: Hand) -> bool {
        self.actions[hand as usize].held
    }
    pub fn punch_grab(&self, hand: Hand) -> bool {
        self.actions[hand as usize].punch_grab
    }

    pub fn state(&self, hand: Hand) -> HandState {
        self.actions[hand as usize].state
    }

    pub fn set(&mut self, hand: Hand, held: bool) {
        let action = &mut self.actions[hand as usize];
        if held && !action.held {
            if action.pending || (action.age > 0 && action.age <= self.tuning.windup_ticks) {
                // A tap followed by a held second press raises this punching hand’s
                // next wall reach without opening another strike or shortening its cooldown.
                action.punch_grab = true;
            } else if action.age == 0 || action.age == self.tuning.length() {
                action.pending = true;
            }
        } else if !held {
            action.punch_grab = false;
        }
        action.held = held;
    }

    pub fn release_inputs(&mut self) {
        for action in &mut self.actions {
            action.pending = false;
            action.held = false;
            action.punch_grab = false;
            // Focus loss retracts a reach, but an accepted strike retains its cooldown.
            if action.state.phase == HandPhase::Reach {
                *action = Action::default();
            }
        }
    }
    pub fn reset(&mut self) {
        self.clear();
        self.next_id = 1;
        self.last_punch = [None; 2];
        self.punch_strength = [1.; 2];
    }
    pub fn clear(&mut self) {
        self.actions = Default::default();
    }

    pub fn allocate_attack(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id = id.checked_add(1).expect("attack ID space exhausted");
        id
    }

    pub fn punch_strength(&self, hand: Hand) -> f32 {
        self.punch_strength[hand as usize]
    }

    pub fn advance(&mut self, hand: Hand, tick: u64) -> Option<[f32; 2]> {
        let started = std::mem::take(&mut self.actions[hand as usize].pending)
            .then(|| self.allocate_attack());
        let action = &mut self.actions[hand as usize];
        let tuning = &self.tuning;
        let (windup, strike) = if action.targeted {
            (tuning.drive.windup_pose_rad, tuning.drive.strike_pose_rad)
        } else {
            (tuning.windup_pose_rad, tuning.strike_pose_rad)
        };
        if let Some(id) = started {
            let side = hand as usize;
            // Each arm recovers separately. Held grabs and taps rejected during cooldown leave the clock alone.
            self.punch_strength[side] = self.last_punch[side].map_or(1., |last| {
                ((tick.saturating_sub(last) as f32 - 9.) / 27.).clamp(0.35, 1.)
            });
            self.last_punch[side] = Some(tick);
            action.age = 1;
            action.state.attack_id = id;
        } else if action.age != 0 && action.age < tuning.length() {
            action.age += 1;
        } else {
            // A completed strike can leave the same hand seeking a grip. Holding
            // input never allocates another attack ID or reopens its damage window.
            if action.held && action.state.attack_id != 0 {
                action.state.phase = HandPhase::Reach;
                return Some(if self.stoop {
                    tuning.stoop.reach_pose_rad
                } else {
                    tuning.reach_pose_rad
                });
            }
            *action = Action::default();
            return None;
        }
        if action.age <= tuning.windup_ticks {
            action.state.phase = HandPhase::WindUp;
            Some(windup)
        } else if action.age <= tuning.windup_ticks + tuning.strike_ticks {
            action.state.phase = HandPhase::Strike;
            Some(strike)
        } else {
            action.state.phase = HandPhase::Recovery;
            let remaining =
                f32::from(tuning.length() - action.age) / f32::from(tuning.recovery_ticks);
            // A held punch settles directly into reach. Folding both arms to the
            // sides and extending them again would kick the torso forward twice.
            let end = if action.held {
                tuning.reach_pose_rad
            } else {
                [0.; 2]
            };
            Some(std::array::from_fn(|i| {
                end[i] + (strike[i] - end[i]) * remaining
            }))
        }
    }
}

#[cfg(test)]
mod spacing_tests {
    use super::*;

    #[test]
    fn quick_punches_weaken_only_the_repeated_arm() {
        let mut hands = Hands::new().unwrap();
        let interval = u64::from(hands.tuning.length());
        for tick in 0..=interval + 36 {
            for side in [Hand::Left, Hand::Right] {
                if (side == Hand::Left && (tick == 0 || tick == interval + 36)) || tick == interval
                {
                    hands.set(side, true);
                    hands.set(side, false);
                }
                hands.advance(side, tick);
            }
            if tick == interval {
                assert!(hands.punch_strength(Hand::Left) < 0.8);
                assert_eq!(hands.punch_strength(Hand::Right), 1.);
            }
        }
        assert_eq!(hands.punch_strength(Hand::Left), 1.);
    }
}
