//! Melee rounds: last beast standing.
//!
//! A round ends when one fighter is left or the stage's deadline passes, and
//! fighters leave only through the stage's elimination volume, never through
//! knockouts (Fandom "Death Barrier"; `GameMode.GetNumRemainingGangsAlive` and
//! its `timer`, melee reference §1).

use super::{Duel, FighterId};
use crate::{CharacterError, Consciousness, MeleePhase, MeleeState, PhysicsConfig};

impl Duel {
    pub fn skyline_match(physics: PhysicsConfig) -> Result<Self, CharacterError> {
        Self::skyline_match_with_players(physics, 2)
    }

    pub fn skyline_match_with_players(
        physics: PhysicsConfig,
        count: usize,
    ) -> Result<Self, CharacterError> {
        let mut game = Self::on_map(physics, count, Some(crate::MapDefinition::skyline()?), None)?;
        game.melee = Some(MeleeState::new(count, 1));
        Ok(game)
    }

    pub fn tour_match(
        physics: PhysicsConfig,
        count: usize,
        match_id: u64,
        wins: u8,
    ) -> Result<Self, CharacterError> {
        let seed = (match_id >> 32) as u32;
        let mut game = Self::on_map(
            physics,
            count,
            Some(crate::MapDefinition::jelly_round(seed, 1)?),
            Some(seed),
        )?;
        game.melee = Some(MeleeState::series(
            count,
            (u64::from(seed) << 32) | 1,
            wins,
        )?);
        Ok(game)
    }

    pub fn match_state(&self) -> Option<&MeleeState> {
        self.melee.as_ref()
    }

    /// Consume the last results tick with a new lineup. Each entry identifies the
    /// previous fighter whose score belongs to this player, or a fresh entrant.
    pub fn start_next_round(
        &mut self,
        previous: &[Option<FighterId>],
    ) -> Result<(), CharacterError> {
        let next = self
            .melee
            .as_ref()
            .ok_or(CharacterError::Invalid("expected a melee match"))?
            .next_lineup(previous)?;
        let map = match self.tour_seed {
            Some(seed) => crate::MapDefinition::jelly_round(seed, next.round_number)?,
            None => crate::MapDefinition::skyline()?,
        };
        let mut game = Self::on_map(
            self.physics.clone(),
            previous.len(),
            Some(map),
            self.tour_seed,
        )?;
        game.melee = Some(next);
        *self = game;
        Ok(())
    }

    /// Advance the countdown and results screens; true while a round is live.
    pub(super) fn playing_tick(&mut self) -> bool {
        let Some(m) = self.melee.as_mut() else {
            return true;
        };
        if m.phase == MeleePhase::Playing {
            return true;
        }
        if m.next_round_due() {
            let previous: Vec<_> = self.fighter_ids().iter().copied().map(Some).collect();
            self.start_next_round(&previous)
                .expect("validated melee round");
        } else {
            m.between_ticks();
        }
        false
    }

    pub fn fall_state(&self, id: FighterId) -> Option<crate::FallState> {
        let arena = self.arena.as_ref()?;
        let pelvis = self.fighters[id as usize]
            .beast
            .part(crate::BodyPart::Pelvis);
        Some(arena.fall_state(&self.world, pelvis))
    }

    pub(super) fn score_round(&mut self) {
        if self.melee.is_none() {
            return;
        }
        let mut ring_out = false;
        let mut alive = 0u8;
        for slot in 0..self.fighters.len() {
            let id = FighterId::ALL[slot];
            if self.fall_state(id).is_some_and(|f| f.below_plane) || self.breath_remaining(id) == 0
            {
                ring_out |= self.fighters[slot].vitals.phase != Consciousness::Eliminated;
                self.eliminate(slot);
            }
            if self.fighters[slot].vitals.phase != Consciousness::Eliminated {
                alive |= 1 << slot;
            }
        }
        let end = self
            .arena
            .as_ref()
            .map_or(u64::MAX, |a| u64::from(a.definition.schedule.end_tick));
        let expired = self.tick >= end;
        self.melee
            .as_mut()
            .expect("checked above")
            .settle(alive, expired, ring_out);
    }
}
