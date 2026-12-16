use super::{BodyPart, Consciousness, Duel};
use crate::physics::immerse;
use rapier3d::prelude::*;

#[derive(Default)]
pub(super) struct Swimmer {
    immersed: u16,
    under: u16,
}

impl Swimmer {
    pub fn breath(&self) -> u16 {
        360u16.saturating_sub(self.under)
    }
}

impl Duel {
    pub(super) fn apply_water(&mut self) {
        let Some(level) = self.map_definition().and_then(|m| m.tour.as_ref()?.water) else {
            return;
        };
        for f in &mut self.fighters {
            if f.eliminated {
                continue;
            }
            let hip = f.beast.position(&self.world, BodyPart::Pelvis);
            let head = f.beast.position(&self.world, BodyPart::Head);
            let s = &mut f.swimmer;
            s.immersed = if hip.y < level + 0.2 {
                s.immersed.saturating_add(1)
            } else {
                s.immersed.saturating_sub(4)
            };
            s.under = if head.y < level - 0.1 {
                s.under.saturating_add(1)
            } else {
                s.under.saturating_sub(3)
            };
            // Follow the tour's finite float budget. Loss of consciousness
            // stops strokes immediately, while rescuing the head restores air.
            let active = f.vitals.phase == Consciousness::Active;
            let reserve = 1. - 0.56 * (f32::from(s.immersed.saturating_sub(720)) / 180.).min(1.);
            let stroke = if active {
                (vector![f.direction[0], 0., f.direction[1]].cap_magnitude(1.) * 7.
                    + Vector::y() * if f.jump { 5.6 } else { 0. })
                    * reserve
            } else {
                Vector::zeros()
            };
            let buoyancy = if active { 1.26 * reserve } else { 0.45 };
            for &part in f.beast.body.parts.iter().chain([&f.beast.body.ball]) {
                immerse(
                    &mut self.world.bodies[part],
                    level,
                    -self.physics.gravity_y,
                    buoyancy,
                    stroke,
                );
            }
        }
    }
}
