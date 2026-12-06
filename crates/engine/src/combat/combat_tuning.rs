use crate::CharacterError;
use serde::Deserialize;

/// Versioned fight-feel tuning from `config/combat.json`.
///
/// These values are gameplay choices, not measured reference-game internals.
/// `docs/research/gang-beasts-mechanics.md` records which behaviors are sourced.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CombatTuning {
    schema_version: u8,
    pub poise: PoiseTuning,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PoiseTuning {
    pub stiffness_nm_per_rad: f32,
    pub damping_nm_s_per_rad: f32,
    pub pelvis_cap_nm: f32,
    pub chest_cap_nm: f32,
    pub minimum_up_y: f32,
    pub engage_up_y: f32,
    pub full_up_y: f32,
    pub airborne_grace_ticks: u16,
    pub airborne_fraction: f32,
    pub falling_support_m_s: f32,
}

impl CombatTuning {
    pub fn bundled() -> Result<Self, CharacterError> {
        let t: Self = serde_json::from_str(include_str!("../../../../config/combat.json"))?;
        let within = |v: f32, lo: f32, hi: f32| (lo..=hi).contains(&v);
        let p = &t.poise;
        // Caps stay bounded so a bad edit cannot turn the upright assist into an
        // unbreakable stabilizer that cancels hits, throws and ledge falls.
        let valid = t.schema_version == 1
            && within(p.stiffness_nm_per_rad, 0., 1500.)
            && within(p.damping_nm_s_per_rad, 0., 200.)
            && within(p.pelvis_cap_nm, 0., 300.)
            && within(p.chest_cap_nm, 0., 300.)
            && within(p.minimum_up_y, 0., 0.95)
            && within(p.full_up_y, p.minimum_up_y, 1.)
            && within(p.engage_up_y, p.full_up_y + 1e-4, 1.)
            && p.airborne_grace_ticks <= 120
            && within(p.airborne_fraction, 0., 1.)
            && within(p.falling_support_m_s, -10., 0.);
        if !valid {
            return Err(CharacterError::Invalid(
                "combat tuning outside supported range",
            ));
        }
        Ok(t)
    }
}
