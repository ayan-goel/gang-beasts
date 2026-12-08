use super::combat_tuning::HitTuning;
use crate::{BodyPart, CharacterError};
use rapier3d::prelude::*;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ImpactTuning {
    schema_version: u8,
    minimum_closing_speed_m_s: f32,
    maximum_damage: f32,
}

/// Where a blow lands relative to the defender's facing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HitAngle {
    Front,
    Side,
    Rear,
}

impl HitAngle {
    /// A blow that pushes along the defender's own facing arrived from behind.
    pub fn classify(defender_forward: Vector<Real>, push: Vector<Real>) -> Self {
        let facing = vector![defender_forward.x, 0., defender_forward.z]
            .try_normalize(1e-4)
            .unwrap_or(Vector::zeros());
        let along = facing.dot(&push);
        if along > 0.5 {
            Self::Rear
        } else if along > -0.5 {
            Self::Side
        } else {
            Self::Front
        }
    }

    pub fn multiplier(self, hits: &HitTuning) -> f32 {
        match self {
            Self::Front => 1.,
            Self::Side => hits.side_multiplier,
            Self::Rear => hits.rear_multiplier,
        }
    }
}

impl ImpactTuning {
    pub fn bundled() -> Result<Self, CharacterError> {
        let config: Self = serde_json::from_str(include_str!("../../../../config/impact.json"))?;
        if config.schema_version != 2
            || !(0.01..=20.).contains(&config.minimum_closing_speed_m_s)
            || !(0.01..=100.).contains(&config.maximum_damage)
        {
            return Err(CharacterError::Invalid(
                "impact tuning outside supported range",
            ));
        }
        Ok(config)
    }

    /// Damage for one qualifying strike contact; `[base, reference_speed]` are the move's.
    ///
    /// Schema 1 derived damage from reduced-mass energy alone, so a landed punch
    /// was worth 0-8 points depending on solver timing and a fighter rarely went
    /// down. Each move now carries a base value; closing speed scales it only
    /// within bounded limits, so a clean hit is consistently meaningful while a
    /// grazing touch is weaker. Energy is still reported for audio and replay.
    pub fn evaluate(
        &self,
        closing: f32,
        masses: [f32; 2],
        region: BodyPart,
        [base, reference_speed]: [f32; 2],
        angle: HitAngle,
        hits: &HitTuning,
    ) -> Option<(f32, f32)> {
        if closing < self.minimum_closing_speed_m_s {
            return None;
        }
        let [a, b] = masses;
        let energy = 0.5 * (a * b / (a + b)) * closing.powi(2);
        let region = match region {
            BodyPart::Head => 1.4,
            BodyPart::Chest => 1.0,
            BodyPart::Pelvis => 0.8,
            BodyPart::LeftUpperArm
            | BodyPart::RightUpperArm
            | BodyPart::LeftForearm
            | BodyPart::RightForearm
            | BodyPart::LeftHand
            | BodyPart::RightHand => 0.5,
            _ => 0.6,
        };
        let damage =
            (base * region * angle.multiplier(hits) * hits.speed_scale(closing, reference_speed))
                .min(self.maximum_damage);
        (damage > 0.0).then_some((energy, damage))
    }
}

impl HitTuning {
    pub fn speed_scale(&self, closing: f32, reference: f32) -> f32 {
        (closing / reference).clamp(self.minimum_speed_scale, self.maximum_speed_scale)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct BodyMotion {
    pose: Isometry<Real>,
    center: Point<Real>,
    linear: Vector<Real>,
    angular: Vector<Real>,
    pub mass: f32,
}
impl BodyMotion {
    pub fn sample(body: &RigidBody) -> Self {
        Self {
            pose: *body.position(),
            center: *body.center_of_mass(),
            linear: *body.linvel(),
            angular: *body.angvel(),
            mass: body.mass(),
        }
    }
    pub fn forward(&self) -> Vector<Real> {
        self.pose.rotation * -Vector::z()
    }
    pub fn point_velocity(&self, local: Point<Real>) -> Vector<Real> {
        self.linear + self.angular.cross(&(self.pose * local - self.center))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn angular_point_motion_region_angle_speed_scale_and_cap() {
        let motion = BodyMotion {
            pose: Isometry::translation(1., 0., 0.),
            center: point![1., 0., 0.],
            linear: vector![0., 4., 0.],
            angular: vector![0., 2., 0.],
            mass: 1.,
        };
        let velocity = motion.point_velocity(point![0.5, 0., 0.]);
        let closing = velocity.dot(&-Vector::z());
        assert_eq!(closing, 1.);
        let tuning = ImpactTuning::bundled().unwrap();
        let combat = super::super::CombatTuning::bundled().unwrap();
        let hits = &combat.hits;
        let eval = |speed: f32, region, base, angle| {
            tuning.evaluate(speed, [1., 3.], region, [base, 3.], angle, hits)
        };
        let (energy, slow) = eval(closing, BodyPart::Chest, 20., HitAngle::Front).unwrap();
        assert_eq!(energy, 0.375);
        // A slow contact keeps the minimum share of the move's base damage.
        assert!((slow - 20. * hits.minimum_speed_scale).abs() < 1e-4);
        let clean = eval(3., BodyPart::Chest, 20., HitAngle::Front).unwrap().1;
        assert!((clean - 20.).abs() < 1e-4);
        let head = eval(3., BodyPart::Head, 20., HitAngle::Front).unwrap().1;
        assert!((head - 28.).abs() < 1e-4);
        let rear = eval(3., BodyPart::Chest, 20., HitAngle::Rear).unwrap().1;
        assert!((rear - 20. * hits.rear_multiplier).abs() < 1e-4);
        assert!(eval(-closing, BodyPart::Chest, 20., HitAngle::Front).is_none());
        assert!(eval(0.49, BodyPart::Chest, 20., HitAngle::Front).is_none());
        assert_eq!(
            eval(100., BodyPart::Head, 80., HitAngle::Rear).unwrap().1,
            90.
        );
    }

    #[test]
    fn hit_angle_uses_the_defenders_facing() {
        let facing = -Vector::z();
        assert_eq!(HitAngle::classify(facing, Vector::z()), HitAngle::Front);
        assert_eq!(HitAngle::classify(facing, -Vector::z()), HitAngle::Rear);
        assert_eq!(HitAngle::classify(facing, Vector::x()), HitAngle::Side);
    }
}
