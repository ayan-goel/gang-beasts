use crate::CharacterError;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct HandTuning {
    schema_version: u8,
    pub aim_cone_cos: f32,
    pub aim_max_rad: f32,
    pub windup_ticks: u8,
    pub strike_ticks: u8,
    pub recovery_ticks: u8,
    pub windup_pose_rad: [f32; 2],
    pub strike_pose_rad: [f32; 2],
    pub lift_pose_rad: [f32; 2],
    pub lift_force_per_hand_n: f32,
    pub lift_chest_clearance_m: f32,
    pub reach_pose_rad: [f32; 2],
    pub stiffness_nm_per_rad: f32,
    pub damping_nm_s_per_rad: f32,
    pub max_torque_nm: f32,
    pub drive: FistDrive,
}

/// Velocity drive that carries a striking fist onto its target.
///
/// Joint targets alone swing the arm in an arc about the shoulder: the fist rose
/// above the opponent's chest and drifted outward, so measured punches at
/// 0.5-0.8 m spacing never touched. The drive steers the fist toward the aimed
/// opponent during the strike window only; a punch with no target in reach
/// keeps its original swing and receives no drive.
#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FistDrive {
    pub speed_m_s: f32,
    pub impulse_cap_n_s: f32,
    pub head_reach_m: f32,
    pub head_minimum_m: f32,
    /// Added to arm length when selecting a target: the drive braces through
    /// the feet, so the trunk leans into a punch rather than the arm alone.
    pub extra_reach_m: f32,
    /// Targeted punches cock the fist at shoulder height and extend straight.
    /// The original low-to-high swing stays for untargeted punches, where it
    /// only matters for reaching ledges and props.
    pub windup_pose_rad: [f32; 2],
    pub strike_pose_rad: [f32; 2],
}

impl HandTuning {
    pub fn bundled() -> Result<Self, CharacterError> {
        let tuning: Self = serde_json::from_str(include_str!("../../../../config/hands.json"))?;
        let valid_pose = |[shoulder, elbow]: [f32; 2]| {
            (-2.4..=2.4).contains(&shoulder) && (0.0..=2.4).contains(&elbow)
        };
        if tuning.schema_version != 2
            || !(0.0..=12.).contains(&tuning.drive.speed_m_s)
            || !(0.0..=10.).contains(&tuning.drive.impulse_cap_n_s)
            || !(0.2..=1.2).contains(&tuning.drive.head_reach_m)
            || !(0.0..=tuning.drive.head_reach_m).contains(&tuning.drive.head_minimum_m)
            || !(0.0..=0.4).contains(&tuning.drive.extra_reach_m)
            || !valid_pose(tuning.drive.windup_pose_rad)
            || !valid_pose(tuning.drive.strike_pose_rad)
            || !(0.5..=1.).contains(&tuning.aim_cone_cos)
            || !(0.0..=0.7).contains(&tuning.aim_max_rad)
            || ![
                tuning.windup_ticks,
                tuning.strike_ticks,
                tuning.recovery_ticks,
            ]
            .into_iter()
            .all(|ticks| (1..=60).contains(&ticks))
            || ![
                tuning.windup_pose_rad,
                tuning.strike_pose_rad,
                tuning.reach_pose_rad,
                tuning.lift_pose_rad,
            ]
            .into_iter()
            .all(valid_pose)
            || !(0.0..=450.).contains(&tuning.lift_force_per_hand_n)
            || !(0.05..=0.5).contains(&tuning.lift_chest_clearance_m)
            || !(0.0..=600.0).contains(&tuning.stiffness_nm_per_rad)
            || !(0.0..=20.0).contains(&tuning.damping_nm_s_per_rad)
            || !(0.0..=150.0).contains(&tuning.max_torque_nm)
        {
            return Err(CharacterError::Invalid(
                "hand timing, pose or motor effort out of bounds",
            ));
        }
        Ok(tuning)
    }
    pub fn length(&self) -> u8 {
        self.windup_ticks + self.strike_ticks + self.recovery_ticks
    }
}
