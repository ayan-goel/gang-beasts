//! Versioned tuning for the beast controller, loaded from `config/beast.json`.

use crate::CharacterError;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BallTuning {
    pub radius_m: f32,
    pub mass_kg: f32,
    pub spin_inertia_kg_m2: f32,
    pub friction: f32,
    pub suspension_stiffness_n_per_m: f32,
    pub suspension_damping_n_s_per_m: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UprightTuning {
    pub rate_per_s: f32,
    pub blend: f32,
    pub max_torque_nm: f32,
    pub air_fraction: f32,
    pub fall_tilt_deg: f32,
    pub fall_ticks: u16,
    /// Rate at which the ball rolls under a drifting centre of mass.
    pub center_per_s: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnTuning {
    pub rate_per_s: f32,
    pub max_yaw_rate_rad_s: f32,
    pub max_torque_nm: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveTuning {
    pub walk_m_s: f32,
    pub run_m_s: f32,
    pub accel_m_s2: f32,
    pub brake_m_s2: f32,
    pub air_accel_m_s2: f32,
    pub run_lean_deg: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JumpTuning {
    pub launch_m_s: f32,
    pub cooldown_ticks: u16,
    pub coyote_ticks: u16,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PostureTuning {
    pub spine_rate_per_s: f32,
    pub spine_max_torque_nm: f32,
    pub neck_rate_per_s: f32,
    pub neck_max_torque_nm: f32,
    pub arm_rate_per_s: f32,
    pub arm_max_torque_nm: f32,
    pub leg_rate_per_s: f32,
    pub leg_max_torque_nm: f32,
    pub stride_rad: f32,
    pub stride_m: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecoveryTuning {
    pub down_ticks: u16,
    pub rise_ticks: u16,
    pub lift_rate_per_s: f32,
    pub max_lift_force_n: f32,
    pub stand_tilt_deg: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BeastTuning {
    schema_version: u8,
    pub ball: BallTuning,
    pub upright: UprightTuning,
    pub turn: TurnTuning,
    #[serde(rename = "move")]
    pub movement: MoveTuning,
    pub jump: JumpTuning,
    pub posture: PostureTuning,
    pub recovery: RecoveryTuning,
}

impl BeastTuning {
    pub fn bundled() -> Result<Self, CharacterError> {
        Self::from_json(include_str!("../../../../config/beast.json"))
    }

    pub fn from_json(text: &str) -> Result<Self, CharacterError> {
        let tuning: Self = serde_json::from_str(text)?;
        tuning.validate()?;
        Ok(tuning)
    }

    /// Reject values that would make the velocity-level drives unstable or
    /// meaningless. A blend above 1 overshoots the target every tick.
    fn validate(&self) -> Result<(), CharacterError> {
        let finite_positive = [
            self.ball.radius_m,
            self.ball.mass_kg,
            self.ball.suspension_stiffness_n_per_m,
            self.ball.suspension_damping_n_s_per_m,
            self.upright.rate_per_s,
            self.upright.max_torque_nm,
            self.turn.rate_per_s,
            self.turn.max_torque_nm,
            self.movement.walk_m_s,
            self.movement.run_m_s,
            self.movement.accel_m_s2,
            self.movement.brake_m_s2,
            self.jump.launch_m_s,
            self.posture.spine_max_torque_nm,
            self.posture.arm_max_torque_nm,
            self.posture.leg_max_torque_nm,
            self.recovery.max_lift_force_n,
        ];
        if self.schema_version != 1
            || finite_positive.iter().any(|v| !v.is_finite() || *v <= 0.)
            || !(0.05..=1.0).contains(&self.upright.blend)
            || !(0.0..=1.0).contains(&self.upright.air_fraction)
            || !(10.0..=89.0).contains(&self.upright.fall_tilt_deg)
            || self.movement.run_m_s < self.movement.walk_m_s
        {
            return Err(CharacterError::Invalid(
                "beast tuning outside supported range",
            ));
        }
        Ok(())
    }
}
