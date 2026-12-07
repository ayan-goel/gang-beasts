mod vitals;
pub use vitals::{Consciousness, Vitals};
pub(crate) use vitals::{HealthRules, WakeButton};
pub(crate) mod combat_tuning;
pub(crate) use combat_tuning::CombatTuning;
mod grip_budget;
pub(crate) use grip_budget::GripBudget;
mod grip_tuning;
mod hands;
pub(crate) use grip_tuning::{GripTuning, MantleTuning};
mod impact;
pub(crate) use impact::{BodyMotion, HitAngle, ImpactTuning};
mod tuning;

pub(crate) use hands::Hands;
pub use hands::{Hand, HandPhase, HandState};
pub(crate) use tuning::HandTuning;
