//! Tap or hold is decided separately for each hand (mechanics §3). Windup
//! starts on press so a tap feels responsive. Only a released tap can strike.

use super::tuning::HandTuning;
use crate::{HandPhase, HandState};
use rapier3d::prelude::*;

#[derive(Clone, Copy, Debug, Default)]
pub struct HandAction {
    pub held: bool,
    pub phase: HandPhase,
    ticks: u16,
    held_ticks: u16,
    guided_ticks: u16,
    pub attack_id: u64,
    last_strike: Option<u64>,
    pressed_at: u64,
    /// Force multiplier of the current strike after the anti-mash decay.
    pub power: f32,
    /// World point the current strike is aimed at, chosen when it is thrown.
    pub target: Option<Point<Real>>,
    /// Set for the tick a new strike starts so the game can pick its target.
    pub just_started: bool,
}

impl HandAction {
    pub fn state(&self) -> HandState {
        HandState {
            phase: self.phase,
            attack_id: self.attack_id,
        }
    }

    pub fn press(&mut self, tick: u64, attack_id: u64, tuning: &HandTuning) {
        if self.held {
            return;
        }
        self.held = true;
        if !matches!(self.phase, HandPhase::Idle | HandPhase::Recovery) {
            return;
        }
        // Spacing restores force; a mashed punch keeps only a fraction of it.
        let gap = self
            .last_strike
            .map_or(u64::MAX, |t| tick.saturating_sub(t));
        let full = u64::from(tuning.spam_full_ticks.max(1));
        let spaced = (gap.min(full) as f32) / full as f32;
        self.power = tuning.spam_minimum + (1.0 - tuning.spam_minimum) * spaced;
        self.pressed_at = tick;
        self.attack_id = attack_id;
        self.phase = HandPhase::WindUp;
        self.ticks = 0;
        self.target = None;
        self.just_started = true;
    }

    pub fn release(&mut self) {
        self.held = false;
        self.held_ticks = 0;
        self.guided_ticks = 0;
        if matches!(self.phase, HandPhase::Reach | HandPhase::Gripping) {
            self.phase = HandPhase::Idle;
            self.ticks = 0;
        }
    }

    /// Drop everything, as a knockout or elimination does.
    pub fn clear(&mut self) {
        let attack_id = self.attack_id;
        *self = Self {
            attack_id,
            ..Self::default()
        };
    }

    pub fn advance(&mut self, tuning: &HandTuning) {
        self.just_started = false;
        self.ticks = self.ticks.saturating_add(1);
        if self.held {
            self.held_ticks = self.held_ticks.saturating_add(1);
        }
        let next = match self.phase {
            // A second press can start during the outgoing strike. Preserve that
            // hold across recovery without generating a second hit or a new ID.
            HandPhase::WindUp | HandPhase::Recovery | HandPhase::Idle
                if self.held_ticks >= tuning.hold_ticks =>
            {
                Some(HandPhase::Reach)
            }
            HandPhase::WindUp if !self.held && self.ticks >= tuning.windup_ticks => {
                self.last_strike = Some(self.pressed_at);
                Some(HandPhase::Strike)
            }
            HandPhase::Strike if self.ticks >= tuning.strike_ticks => Some(HandPhase::Recovery),
            HandPhase::Recovery if self.ticks >= tuning.recovery_ticks => Some(HandPhase::Idle),
            _ => None,
        };
        if let Some(phase) = next {
            self.phase = phase;
            self.ticks = 0;
        }
    }

    pub fn approaching(&self) -> bool {
        self.phase == HandPhase::Reach && self.guided_ticks < 48
    }

    pub fn guide(&mut self) {
        if self.approaching() {
            self.guided_ticks += 1;
        }
    }

    pub fn starts_strike(&self) -> bool {
        self.striking() && self.ticks == 0
    }

    /// Whether this hand's fist counts as a strike for damage this tick.
    pub fn striking(&self) -> bool {
        self.phase == HandPhase::Strike
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tuning() -> HandTuning {
        super::super::tuning::BrawlTuning::bundled().unwrap().hands
    }

    #[test]
    fn tap_punches_and_returns_to_idle() {
        let t = tuning();
        let mut h = HandAction::default();
        h.press(100, 1, &t);
        h.release();
        let mut phases = vec![h.phase];
        for _ in 0..40 {
            h.advance(&t);
            if phases.last() != Some(&h.phase) {
                phases.push(h.phase);
            }
        }
        assert_eq!(
            phases,
            [
                HandPhase::WindUp,
                HandPhase::Strike,
                HandPhase::Recovery,
                HandPhase::Idle
            ]
        );
    }

    #[test]
    fn holding_reaches_until_released() {
        let t = tuning();
        let mut h = HandAction::default();
        h.press(100, 1, &t);
        for _ in 0..60 {
            h.advance(&t);
        }
        assert_eq!(h.phase, HandPhase::Reach);
        h.release();
        assert_eq!(h.phase, HandPhase::Idle);
    }

    #[test]
    fn mashed_punches_lose_force_and_spaced_ones_recover_it() {
        let t = tuning();
        let mut h = HandAction::default();
        h.press(100, 1, &t);
        assert!((h.power - 1.0).abs() < 1e-6);
        h.release();
        for _ in 0..20 {
            h.advance(&t);
        }
        h.press(120, 2, &t);
        let mashed = h.power;
        h.release();
        for _ in 0..80 {
            h.advance(&t);
        }
        h.press(200, 3, &t);
        assert!(mashed < 0.8, "mashed punch kept {mashed}");
        assert!((h.power - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_second_press_during_a_punch_can_be_held_for_a_grab() {
        let t = tuning();
        let mut h = HandAction::default();
        h.press(0, 1, &t);
        h.release();
        for _ in 0..t.windup_ticks {
            h.advance(&t);
        }
        assert!(h.striking());
        h.press(t.windup_ticks.into(), 2, &t);
        for _ in 0..60 {
            h.advance(&t);
        }
        assert_eq!(h.phase, HandPhase::Reach);
        assert_eq!(h.attack_id, 1);
        h.release();
        assert_eq!(h.phase, HandPhase::Idle);
    }
}
