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
    pub hits: HitTuning,
    pub reactions: ReactionTuning,
    pub throw: ThrowTuning,
    pub landing: LandingTuning,
    pub tone: ToneTuning,
    pub knockdown: KnockdownTuning,
}

/// How a knocked-down fighter leaves its feet.
///
/// A heavy blow (at or above `launch_damage`) sends the body flying along the
/// blow, faster and higher as damage approaches `launch_full_damage`, with a
/// tumble. A knockdown from accumulated chip damage keeps only `crumple_keep`
/// of the body's horizontal motion so it folds where it stands.
#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct KnockdownTuning {
    pub launch_damage: f32,
    pub launch_full_damage: f32,
    pub launch_speed_m_s: [f32; 2],
    pub launch_up_fraction: f32,
    pub launch_spin_rad_s: f32,
    pub crumple_keep: f32,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ToneTuning {
    pub neck: [f32; 3],
    pub upper_arm: [f32; 3],
    pub forearm: [f32; 3],
    /// Fraction of motor torque a knocked-out fighter keeps toward a tucked
    /// crumple, so it falls in a heap rather than splaying.
    pub knockout_effort: f32,
    /// Applied only while knocked out or waking.
    pub limb_angular_damping: f32,
    pub trunk_angular_damping: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LandingTuning {
    pub safe_speed_m_s: f32,
    pub full_impulse_n_s: f32,
    pub damage_per_m_s: f32,
    pub maximum_damage: f32,
}

/// Release assistance for a fighter thrown from a lift.
///
/// Letting go of a raised body only kept the arms' own momentum, about 0.6 m of
/// travel, so throwing someone off a roof meant walking them to the edge. A
/// release while lifting a body clear of the lifter's hips adds one velocity
/// change per throw, not per hand, and the thrown fighter tumbles without
/// upright assist for a short time.
#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ThrowTuning {
    pub forward_speed_m_s: f32,
    pub full_swing_speed_m_s: f32,
    pub upward_speed_m_s: f32,
    /// How far above the lifter's pelvis the target's pelvis must be.
    pub minimum_lift_m: f32,
    pub tumble_ticks: u16,
}

/// How a struck fighter is moved and unsettled by a landed hit.
#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReactionTuning {
    pub punch_knockback_n_s: f32,
    pub headbutt_knockback_n_s: f32,
    /// Share of the knockback aimed upward, so a hit lifts weight off the feet.
    pub lift_fraction: f32,
    /// Share of the knockback applied to head and chest only, which tips the
    /// trunk back instead of sliding the whole rig.
    pub upper_body_share: f32,
    pub punch_stagger: f32,
    pub headbutt_stagger: f32,
    pub stagger_ticks: u16,
    /// Ticks after a hit during which an idle, tipped fighter re-engages its
    /// locomotion leg motors to stand back up.
    pub steady_ticks: u16,
    /// `[head, chest]` angular velocity kicks that snap the head and trunk back
    /// along the blow. The neck and waist motors then pull them upright again,
    /// which is the whiplash seen in reference footage.
    pub punch_whip_rad_s: [f32; 2],
    pub headbutt_whip_rad_s: [f32; 2],
}

/// Per-move strike values. A clean hit is worth a fixed share of the 100-point
/// consciousness pool; closing speed scales it only within bounded limits.
#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct HitTuning {
    /// Closing speed that earns full base damage. The head travels about half
    /// as fast as a fist but carries the trunk behind it, so it has its own.
    pub punch_reference_speed_m_s: f32,
    pub headbutt_reference_speed_m_s: f32,
    pub minimum_speed_scale: f32,
    pub maximum_speed_scale: f32,
    pub dropkick_damage: f32,
    pub dropkick_reference_speed_m_s: f32,
    pub kick_damage: f32,
    pub kick_reference_speed_m_s: f32,
    pub punch_damage: f32,
    pub headbutt_damage: f32,
    pub side_multiplier: f32,
    pub rear_multiplier: f32,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PoiseTuning {
    pub stiffness_nm_per_rad: f32,
    pub damping_nm_s_per_rad: f32,
    pub pelvis_cap_nm: f32,
    pub chest_cap_nm: f32,
    /// Per thigh and shin, used only while a hit latch is set.
    pub leg_cap_nm: f32,
    pub minimum_up_y: f32,
    pub engage_up_y: f32,
    pub full_up_y: f32,
    /// Once engaged, the assist holds until the body is this upright again.
    /// Without the latch a tipped fighter came to rest inside the ramp, where
    /// partial assist exactly balanced gravity, and hung leaning back.
    pub release_up_y: f32,
    pub airborne_grace_ticks: u16,
    pub airborne_fraction: f32,
    pub falling_support_m_s: f32,
    /// Cap multiplier while lifting with an attached hand: holding a 40 kg body
    /// at arm's length adds about 200 N·m of forward moment.
    pub carry_multiplier: f32,
}

impl CombatTuning {
    pub fn bundled() -> Result<Self, CharacterError> {
        let t: Self = serde_json::from_str(include_str!("../../../../config/combat.json"))?;
        let within = |v: f32, lo: f32, hi: f32| (lo..=hi).contains(&v);
        let p = &t.poise;
        let h = &t.hits;
        let r = &t.reactions;
        // Caps stay bounded so a bad edit cannot turn the upright assist into an
        // unbreakable stabilizer that cancels hits, throws and ledge falls.
        let valid = t.schema_version == 1
            && within(p.stiffness_nm_per_rad, 0., 1500.)
            && within(p.damping_nm_s_per_rad, 0., 200.)
            && within(p.pelvis_cap_nm, 0., 300.)
            && within(p.chest_cap_nm, 0., 300.)
            && within(p.leg_cap_nm, 0., 150.)
            && within(p.minimum_up_y, 0., 0.95)
            && within(p.full_up_y, p.minimum_up_y, 1.)
            && within(p.engage_up_y, p.full_up_y + 1e-4, 1.)
            && within(p.release_up_y, p.engage_up_y, 1.)
            && p.airborne_grace_ticks <= 120
            && within(p.airborne_fraction, 0., 1.)
            && within(p.falling_support_m_s, -10., 0.)
            && within(p.carry_multiplier, 1., 4.)
            && within(h.punch_reference_speed_m_s, 0.5, 20.)
            && within(h.headbutt_reference_speed_m_s, 0.5, 20.)
            && within(h.minimum_speed_scale, 0.1, 1.)
            && within(h.maximum_speed_scale, 1., 3.)
            && within(h.dropkick_damage, 0., 100.)
            && within(h.dropkick_reference_speed_m_s, 0.5, 20.)
            && within(h.kick_damage, 0., 100.)
            && within(h.kick_reference_speed_m_s, 0.5, 20.)
            && within(h.punch_damage, 0., 100.)
            && within(h.headbutt_damage, 0., 100.)
            && within(h.side_multiplier, 1., 3.)
            && within(h.rear_multiplier, 1., 3.)
            && within(r.punch_knockback_n_s, 0., 120.)
            && within(r.headbutt_knockback_n_s, 0., 160.)
            && within(r.lift_fraction, 0., 0.5)
            && within(r.upper_body_share, 0., 1.)
            && within(r.punch_stagger, 0., 1.)
            && within(r.headbutt_stagger, 0., 1.)
            && (1..=180).contains(&r.stagger_ticks)
            && r.steady_ticks <= 600
            && within(t.landing.safe_speed_m_s, 1.5, 20.)
            && within(t.landing.full_impulse_n_s, 12., 500.)
            && within(t.landing.damage_per_m_s, 0., 20.)
            && within(t.landing.maximum_damage, 0., 100.)
            && within(t.throw.forward_speed_m_s, 0., 8.)
            && within(t.throw.full_swing_speed_m_s, 0.5, 12.)
            && within(t.throw.upward_speed_m_s, 0., 6.)
            && within(t.throw.minimum_lift_m, 0., 1.5)
            && t.throw.tumble_ticks <= 180
            && [t.tone.neck, t.tone.upper_arm, t.tone.forearm]
                .iter()
                .all(|[k, d, c]| {
                    within(*k, 0., 300.) && within(*d, 0., 20.) && within(*c, 0., 80.)
                })
            && within(t.tone.knockout_effort, 0., 0.5)
            && within(t.tone.limb_angular_damping, 0., 5.)
            && within(t.tone.trunk_angular_damping, 0., 5.)
            && [r.punch_whip_rad_s, r.headbutt_whip_rad_s]
                .iter()
                .flatten()
                .all(|w| within(*w, 0., 30.))
            && within(t.knockdown.launch_damage, 1., 100.)
            && within(
                t.knockdown.launch_full_damage,
                t.knockdown.launch_damage + 1.,
                200.,
            )
            && t.knockdown
                .launch_speed_m_s
                .iter()
                .all(|v| within(*v, 0., 8.))
            && t.knockdown.launch_speed_m_s[0] <= t.knockdown.launch_speed_m_s[1]
            && within(t.knockdown.launch_up_fraction, 0., 1.)
            && within(t.knockdown.launch_spin_rad_s, 0., 20.)
            && within(t.knockdown.crumple_keep, 0., 1.);
        if !valid {
            return Err(CharacterError::Invalid(
                "combat tuning outside supported range",
            ));
        }
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn bundled_tuning_is_valid_and_headbutts_outrank_punches() {
        let t = super::CombatTuning::bundled().unwrap();
        assert!(t.hits.headbutt_damage > 1.5 * t.hits.punch_damage);
        assert!(t.hits.rear_multiplier > t.hits.side_multiplier);
    }
}
