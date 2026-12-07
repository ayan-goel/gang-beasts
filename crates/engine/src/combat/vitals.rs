use crate::{CharacterError, TICK_SECONDS};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct HealthRules {
    schema_version: u8,
    max_health: f32,
    regen_delay_ticks: u16,
    regen_points_per_s: f32,
    /// Damage in a single tick that knocks a fighter down whatever its health.
    /// Gang Beasts' developers describe the same rule at 40 points of 100; it
    /// is what makes a clean headbutt, or a hit from behind, put someone down.
    instant_knockout_damage: f32,
    first_ko_ticks: u16,
    extra_ko_ticks: u16,
    max_ko_ticks: u16,
    wake_health: f32,
    wake_ticks: u16,
    post_wake_protection_ticks: u16,
    mash_interval_ticks: u16,
    pub(crate) mash_reduction_ticks: u16,
    mash_health: f32,
}

impl HealthRules {
    pub fn bundled() -> Result<Self, CharacterError> {
        let rules: Self =
            serde_json::from_str(include_str!("../../../../config/consciousness.json"))?;
        if rules.schema_version != 3
            || !(1.0..=1000.).contains(&rules.instant_knockout_damage)
            || !(1.0..=1000.).contains(&rules.max_health)
            || !(0.1..=rules.max_health).contains(&rules.wake_health)
            || !(0.0..=100.).contains(&rules.regen_points_per_s)
            || !(1..=3600).contains(&rules.regen_delay_ticks)
            || !(1..=3600).contains(&rules.max_ko_ticks)
            || !(1..=rules.max_ko_ticks).contains(&rules.first_ko_ticks)
            || rules.extra_ko_ticks > rules.max_ko_ticks
            || !(1..=180).contains(&rules.wake_ticks)
            || !(1..=1800).contains(&rules.post_wake_protection_ticks)
            || !(1..=600).contains(&rules.mash_interval_ticks)
            || !(1..=rules.mash_interval_ticks).contains(&rules.mash_reduction_ticks)
            || !(0.0..=rules.max_health).contains(&rules.mash_health)
        {
            return Err(CharacterError::Invalid(
                "consciousness tuning outside supported range",
            ));
        }
        Ok(rules)
    }

    pub(crate) fn ko_ticks(&self, count: u32) -> u64 {
        (u64::from(self.first_ko_ticks)
            + u64::from(count.saturating_sub(1)) * u64::from(self.extra_ko_ticks))
        .min(self.max_ko_ticks.into())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Consciousness {
    Active,
    KnockedOut,
    Recovering,
    Eliminated,
}

#[derive(Clone, Copy)]
pub(crate) enum WakeButton {
    Jump,
    LeftHand,
    RightHand,
    Headbutt,
    Kick,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vitals {
    pub health: f32,
    pub phase: Consciousness,
    pub knockouts: u32,
    pub since_tick: u64,
    last_damage: u64,
    held_buttons: u8,
    wake_presses: u8,
    next_mash: u64,
    recovery_credit: u16,
}

impl Vitals {
    pub(crate) fn new(rules: &HealthRules) -> Self {
        Self {
            health: rules.max_health,
            phase: Consciousness::Active,
            knockouts: 0,
            since_tick: 0,
            last_damage: 0,
            held_buttons: 0,
            wake_presses: 0,
            next_mash: 0,
            recovery_credit: 0,
        }
    }

    pub(crate) fn wake_input(&mut self, button: WakeButton, down: bool) {
        let bit = 1 << button as u8;
        if down {
            if self.phase == Consciousness::KnockedOut && self.held_buttons & bit == 0 {
                self.wake_presses |= bit;
            }
            self.held_buttons |= bit;
        } else {
            self.held_buttons &= !bit;
        }
    }

    pub(crate) fn cancel_wake_input(&mut self, button: WakeButton) {
        let bit = 1 << button as u8;
        self.held_buttons &= !bit;
        self.wake_presses &= !bit;
    }

    pub(crate) fn effective_damage(self, tick: u64, raw: f32, rules: &HealthRules) -> f32 {
        if self.knockouts == 0 || self.phase != Consciousness::Active {
            return raw;
        }
        let active_ticks = tick.saturating_sub(self.since_tick);
        raw * (active_ticks as f32 / f32::from(rules.post_wake_protection_ticks)).min(1.)
    }

    pub(crate) fn waking_effort(self, tick: u64, rules: &HealthRules) -> f32 {
        (tick.saturating_sub(self.since_tick) as f32 / f32::from(rules.wake_ticks)).min(1.)
    }

    pub(crate) fn advance(
        &mut self,
        tick: u64,
        damage: f32,
        rules: &HealthRules,
    ) -> Option<Consciousness> {
        let elapsed = tick - self.since_tick;
        let damage = self.effective_damage(tick, damage, rules);
        // Inputs are consumed at a completed tick. All buttons share the same
        // cooldown, so a chord, a held heartbeat and a burst of packets cannot stack.
        let pressed = std::mem::take(&mut self.wake_presses) != 0;
        if self.phase == Consciousness::KnockedOut && pressed && tick >= self.next_mash {
            self.next_mash = tick + u64::from(rules.mash_interval_ticks);
            self.recovery_credit = self
                .recovery_credit
                .saturating_add(rules.mash_reduction_ticks);
            self.health = (self.health + rules.mash_health).min(rules.max_health);
        }
        let next = match self.phase {
            Consciousness::Active if damage > 0. => {
                self.last_damage = tick;
                self.health = (self.health - damage).max(0.);
                if self.health > 0. && damage < rules.instant_knockout_damage {
                    return None;
                }
                self.health = 0.;
                self.recovery_credit = 0;
                self.next_mash = tick;
                self.knockouts = self.knockouts.saturating_add(1);
                Consciousness::KnockedOut
            }
            Consciousness::Active => {
                if tick - self.last_damage >= rules.regen_delay_ticks.into() {
                    self.health = (self.health + rules.regen_points_per_s * TICK_SECONDS)
                        .min(rules.max_health);
                }
                return None;
            }
            // Contacts during the down and wake phases cannot restart either deadline.
            Consciousness::KnockedOut
                if elapsed + u64::from(self.recovery_credit) >= rules.ko_ticks(self.knockouts)
                    || self.health >= rules.max_health =>
            {
                self.health = rules.wake_health;
                Consciousness::Recovering
            }
            Consciousness::Recovering if elapsed >= rules.wake_ticks.into() => {
                Consciousness::Active
            }
            _ => return None,
        };
        self.phase = next;
        self.since_tick = tick;
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_knockouts_have_bounded_distinct_deadlines_even_under_continuous_hits() {
        let rules = HealthRules::bundled().unwrap();
        let mut vitals = Vitals::new(&rules);
        let mut tick = 10;
        let mut previous = 0;
        for n in 1..=13 {
            assert_eq!(
                vitals.advance(tick, 100., &rules),
                Some(Consciousness::KnockedOut)
            );
            assert_eq!(vitals.knockouts, n);
            // Each knockdown keeps a fighter down longer than the last, to the cap.
            let down = rules.ko_ticks(n);
            assert_eq!(down, (180 + 60 * u64::from(n - 1)).min(540));
            assert!(down > previous || down == 540);
            previous = down;
            let wake = tick + down;
            for t in tick + 1..wake {
                assert_eq!(vitals.advance(t, 35., &rules), None);
            }
            assert_eq!(vitals.health, 0.);
            assert_eq!(
                vitals.advance(wake, 35., &rules),
                Some(Consciousness::Recovering)
            );
            assert_eq!(vitals.health, 100.);
            for t in wake + 1..wake + 30 {
                assert_eq!(vitals.advance(t, 35., &rules), None);
                assert_eq!(vitals.waking_effort(t, &rules), (t - wake) as f32 / 30.);
            }
            assert_eq!(
                vitals.advance(wake + 30, 35., &rules),
                Some(Consciousness::Active)
            );
            // Test the escalation cap using full-strength blows after the wake protection ends.
            tick = wake + 30 + u64::from(rules.post_wake_protection_ticks);
        }
    }

    #[test]
    fn one_heavy_hit_knocks_down_but_lighter_hits_must_accumulate() {
        let rules = HealthRules::bundled().unwrap();
        let mut vitals = Vitals::new(&rules);
        assert_eq!(vitals.advance(1, 39.9, &rules), None);
        assert_eq!(vitals.advance(2, 39.9, &rules), None);
        assert_eq!(
            vitals.advance(3, 39.9, &rules),
            Some(Consciousness::KnockedOut)
        );
        let mut fresh = Vitals::new(&rules);
        assert_eq!(
            fresh.advance(1, 40., &rules),
            Some(Consciousness::KnockedOut)
        );
        assert_eq!(fresh.health, 0.);
    }
    #[test]
    fn post_wake_protection_fades_without_restarting_when_hit() {
        let rules = HealthRules::bundled().unwrap();
        let mut v = Vitals::new(&rules);
        assert_eq!(v.advance(1, 40., &rules), Some(Consciousness::KnockedOut));
        assert_eq!(
            v.advance(181, 100., &rules),
            Some(Consciousness::Recovering)
        );
        assert_eq!(v.advance(211, 100., &rules), Some(Consciousness::Active));
        assert_eq!(v.effective_damage(211, 80., &rules), 0.);
        assert_eq!(v.advance(212, 80., &rules), None);
        assert!(v.health > 99.);
        let before = v.health;
        assert_eq!(v.advance(331, 50., &rules), None);
        assert_eq!(v.health, before - 25.);
        assert_eq!(v.advance(451, 40., &rules), Some(Consciousness::KnockedOut));
    }
}
