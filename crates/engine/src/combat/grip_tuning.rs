use crate::CharacterError;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GripTuning {
    schema_version: u8,
    pub reach_gap_m: f32,
    pub reach_assist: ReachAssist,
    pub stiffness_n_m: f32,
    pub damping_n_s_m: f32,
    pub maximum_force_n: f32,
    pub costs: GripCosts,
    pub mantle: MantleTuning,
}

/// Bounded pull of a reaching hand toward a nearby opponent surface.
#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReachAssist {
    pub range_m: f32,
    pub speed_m_s: f32,
    pub impulse_cap_n_s: f32,
    pub stoop_range_m: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GripCosts {
    pub maximum_stamina: f32,
    pub one_hand_per_s: f32,
    pub two_hand_per_s: f32,
    pub walking_base_fraction: f32,
    pub regeneration_per_s: f32,
    pub recovery_delay_ticks: u16,
    pub reference_force_n: f32,
    pub load_rate: f32,
    pub maximum_extra_per_s: f32,
    pub break_force_n: f32,
    pub ledge_break_force_n: f32,
    pub ledge_break_after_ticks: u16,
    pub break_after_ticks: u16,
    pub smoothing_s: f32,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MantleTuning {
    pub one_hand_force_n: f32,
    pub two_hand_force_n: f32,
    pub speed_m_s: f32,
    pub stamina_per_s: f32,
    pub maximum_ticks: u16,
    pub punch_grab_height_m: f32,
    pub foot_reach_m: f32,
    pub foot_brace_force_n: f32,
    pub spring_speed_m_s: f32,
    pub spring_window_ticks: u16,
    pub spring_retained_fraction: f32,
}

impl MantleTuning {
    fn valid(self) -> bool {
        (1.0..=1500.).contains(&self.one_hand_force_n)
            && (self.one_hand_force_n..=1500.).contains(&self.two_hand_force_n)
            && (0.1..=3.).contains(&self.speed_m_s)
            && (0.1..=30.).contains(&self.stamina_per_s)
            && (1..=360).contains(&self.maximum_ticks)
            && (0.0..=0.3).contains(&self.punch_grab_height_m)
            && (0.0..=0.65).contains(&self.foot_reach_m)
            && (0.0..=100.).contains(&self.foot_brace_force_n)
            && (0.1..=4.).contains(&self.spring_speed_m_s)
            && (1..=60).contains(&self.spring_window_ticks)
            && (0.1..=0.95).contains(&self.spring_retained_fraction)
    }
}

impl GripCosts {
    fn valid(&self, ceiling: f32) -> bool {
        (1.0..=1000.).contains(&self.maximum_stamina)
            && (0.01..=100.).contains(&self.one_hand_per_s)
            && (self.one_hand_per_s..=100.).contains(&self.two_hand_per_s)
            && (0.1..=1.).contains(&self.walking_base_fraction)
            && (0.01..=100.).contains(&self.regeneration_per_s)
            && self.recovery_delay_ticks <= 600
            && (1.0..=ceiling).contains(&self.reference_force_n)
            && (0.0..=100.).contains(&self.load_rate)
            && (0.0..=100.).contains(&self.maximum_extra_per_s)
            && (self.reference_force_n..=ceiling).contains(&self.break_force_n)
            && (self.break_force_n..=ceiling).contains(&self.ledge_break_force_n)
            // Reserve time for the force filter within the bundled 80 kg fixture's 1.5 s break deadline.
            && (self.break_after_ticks..=75).contains(&self.ledge_break_after_ticks)
            && (2..=120).contains(&self.break_after_ticks)
            && (0.001..=1.0).contains(&self.smoothing_s)
    }
}

impl GripTuning {
    pub fn bundled() -> Result<Self, CharacterError> {
        let config: Self = serde_json::from_str(include_str!("../../../../config/grip.json"))?;
        let assist = config.reach_assist;
        if config.schema_version != 2
            || !(0.0..=0.6).contains(&assist.range_m)
            || !(0.0..=8.).contains(&assist.speed_m_s)
            || !(0.0..=5.).contains(&assist.impulse_cap_n_s)
            || !(0.0..=1.0).contains(&assist.stoop_range_m)
            || !config.mantle.valid()
            || !config.costs.valid(config.maximum_force_n)
            || !(0.0..=0.04).contains(&config.reach_gap_m)
            || !(1.0..=10000.).contains(&config.stiffness_n_m)
            || !(1.0..=500.).contains(&config.damping_n_s_m)
            || !(1.0..=3000.).contains(&config.maximum_force_n)
        {
            return Err(CharacterError::Invalid(
                "grip tuning outside supported range",
            ));
        }
        Ok(config)
    }
}
