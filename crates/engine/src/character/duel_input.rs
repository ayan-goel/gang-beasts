use super::{Duel, FighterId};
use crate::{CharacterError, Hand, combat::WakeButton};

impl Duel {
    pub fn set_input(
        &mut self,
        who: FighterId,
        direction: [f32; 2],
        running: bool,
    ) -> Result<(), CharacterError> {
        if !self.accepts_input(who) {
            if !direction.iter().all(|v| v.is_finite()) {
                return Err(CharacterError::Invalid("movement intent must be finite"));
            }
            return Ok(());
        }
        self.fighters[who as usize]
            .walking
            .set_input(direction, running)
    }
    pub fn set_kick(&mut self, who: FighterId, held: bool) {
        self.vitals[who as usize].wake_input(WakeButton::Kick, held);
        if !held || self.accepts_input(who) {
            self.fighters[who as usize].kick.input(held, self.tick);
        }
    }
    pub fn clear_kick(&mut self, who: FighterId) {
        self.vitals[who as usize].cancel_wake_input(WakeButton::Kick);
        self.fighters[who as usize].kick.clear();
    }
    pub fn set_headbutt(&mut self, who: FighterId, held: bool) {
        let pressed = held && !self.vitals[who as usize].button_held(WakeButton::Headbutt);
        self.vitals[who as usize].wake_input(WakeButton::Headbutt, held);
        if !held {
            self.pulls[who as usize].handstand = false;
        }
        let active = self.accepts_input(who);
        let fighter = &mut self.fighters[who as usize];
        if pressed && active && fighter.kick.drop_rules().is_some() {
            if !fighter.walking.state.feet.contains(&true) {
                fighter.kick.request_acceleration();
            }
        } else if !held || (pressed && active && fighter.walking.state.recovery_strength == 0.) {
            fighter.headbutt.input(held, &fighter.walking);
        }
    }
    pub fn clear_headbutt(&mut self, who: FighterId) {
        self.vitals[who as usize].cancel_wake_input(WakeButton::Headbutt);
        self.fighters[who as usize].kick.clear_acceleration();
        self.fighters[who as usize].headbutt.clear_input();
        self.pulls[who as usize].handstand = false;
        self.throws[who as usize].clear_flip();
    }
    pub fn set_lift(&mut self, who: FighterId, held: bool) {
        let i = who as usize;
        let active = self.accepts_input(who);
        // Resolve after all buttons for this frame: releasing both hands too is a drop.
        if active && self.lifting[i] && !held {
            self.throws[i].lower = true;
        }
        self.lifting[i] = held && active;
    }
    pub fn set_jump(&mut self, who: FighterId, held: bool) {
        let pressed = held && !self.vitals[who as usize].button_held(WakeButton::Jump);
        self.vitals[who as usize].wake_input(WakeButton::Jump, held);
        if self.accepts_input(who) {
            self.fighters[who as usize].kick.jump_input(held, self.tick);
            let on_lip = [Hand::Left, Hand::Right]
                .into_iter()
                .any(|h| self.grips.lip_anchor(who, h).is_some());
            if pressed && !self.vitals[who as usize].button_held(WakeButton::Headbutt) {
                self.register_spring_press(who);
            }
            let pull = &mut self.pulls[who as usize];
            if held && !pull.held {
                pull.held = true;
                pull.handstand =
                    on_lip && self.vitals[who as usize].button_held(WakeButton::Headbutt);
            } else if !held {
                *pull = Default::default();
            }
            if held
                && (on_lip
                    || [Hand::Left, Hand::Right]
                        .into_iter()
                        .any(|h| self.grips.wall_anchor(who, h).is_some()))
            {
                self.fighters[who as usize].walking.clear_jump_input();
            } else {
                let fighter = &mut self.fighters[who as usize];
                if pressed && fighter.walking.state.feet.contains(&true) {
                    fighter.kick.prepare_flip();
                }
                fighter.walking.set_jump(held);
            }
        }
    }
    pub fn set_hand(&mut self, who: FighterId, hand: Hand, held: bool) {
        let button = match hand {
            Hand::Left => WakeButton::LeftHand,
            Hand::Right => WakeButton::RightHand,
        };
        self.vitals[who as usize].wake_input(button, held);
        // A fall can switch the arm to its get-up pose while the grip persists.
        // A repeated held input cannot start a punch with that attached hand.
        if held && (self.grips.attached(who, hand) || !self.accepts_input(who)) {
            return;
        }
        if !held {
            let grip = self.grips.state(who, hand);
            self.grips.release(&mut self.world, who, hand);
            if let Some(grip) = grip {
                self.throw_if_released(who, hand, grip);
            }
        }
        let fighter = &mut self.fighters[who as usize];
        if fighter.walking.state.recovery_strength == 0.0 {
            fighter.hands.set(hand, held);
        }
    }
    pub fn clear_hands(&mut self, who: FighterId) {
        self.vitals[who as usize].cancel_wake_input(WakeButton::LeftHand);
        self.vitals[who as usize].cancel_wake_input(WakeButton::RightHand);
        self.release_hands(who);
    }

    pub(super) fn release_hands(&mut self, who: FighterId) {
        self.fighters[who as usize].hands.release_inputs();
        for hand in [Hand::Left, Hand::Right] {
            self.grips.release(&mut self.world, who, hand);
        }
    }
    pub fn clear_jump(&mut self, who: FighterId) {
        self.vitals[who as usize].cancel_wake_input(WakeButton::Jump);
        self.fighters[who as usize].kick.clear_jump();
        self.springs[who as usize].clear_input();
        self.pulls[who as usize] = Default::default();
        self.fighters[who as usize].walking.clear_jump_input();
    }
}
