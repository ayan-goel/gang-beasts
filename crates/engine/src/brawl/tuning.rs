//! Melee tuning loaded from `config/brawl.json`. Values not published by any
//! source are ours and are marked as such in docs/remake/ROADMAP.md.

use crate::CharacterError;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandTuning {
    pub windup_ticks: u16,
    pub hold_ticks: u16,
    pub plant_impulse_n_s: f32,
    pub fist_impulse_n_s: f32,
    pub strike_ticks: u16,
    pub recovery_ticks: u16,
    /// Multiplier on the arm's torque budget while the punch is driven.
    pub strike_strength: f32,
    pub reach_strength: f32,
    pub target_range_m: f32,
    pub target_cone_deg: f32,
    /// Spacing at which a punch reaches full force; Gang Beasts decays the
    /// force of mashed strikes (`inputSpamForceModifier`, research §3).
    pub spam_full_ticks: u16,
    pub spam_minimum: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DamageTuning {
    pub minimum_closing_m_s: f32,
    pub strike_floor_n_s: f32,
    pub strike_per_n_s: f32,
    pub bump_floor_n_s: f32,
    pub bump_per_n_s: f32,
    pub world_floor_n_s: f32,
    pub world_per_n_s: f32,
    pub head: f32,
    pub chest: f32,
    pub pelvis: f32,
    pub limb: f32,
    pub extremity: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrawlTuning {
    schema_version: u8,
    pub hands: HandTuning,
    pub damage: DamageTuning,
}

impl BrawlTuning {
    pub fn bundled() -> Result<Self, CharacterError> {
        let tuning: Self = serde_json::from_str(include_str!("../../../../config/brawl.json"))?;
        let h = &tuning.hands;
        let d = &tuning.damage;
        let positive = [
            h.strike_strength,
            h.plant_impulse_n_s,
            h.fist_impulse_n_s,
            h.reach_strength,
            h.target_range_m,
            d.minimum_closing_m_s,
            d.strike_per_n_s,
            d.bump_per_n_s,
            d.world_per_n_s,
            d.head,
            d.chest,
            d.pelvis,
            d.limb,
            d.extremity,
        ];
        if tuning.schema_version != 1
            || positive.iter().any(|v| !v.is_finite() || *v <= 0.0)
            || h.windup_ticks == 0
            || h.hold_ticks <= h.windup_ticks
            || h.strike_ticks == 0
            || h.recovery_ticks == 0
            || h.spam_full_ticks == 0
            || !(0.0..=180.0).contains(&h.target_cone_deg)
            || [d.bump_floor_n_s, d.world_floor_n_s, d.strike_floor_n_s]
                .iter()
                .any(|v| !v.is_finite() || *v < 0.)
            || !(0.0..=1.0).contains(&h.spam_minimum)
        {
            return Err(CharacterError::Invalid(
                "brawl tuning outside supported range",
            ));
        }
        Ok(tuning)
    }
}
