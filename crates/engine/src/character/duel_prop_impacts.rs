use super::Duel;
use crate::{ArenaKind, Hand, combat::BodyMotion};
use rapier3d::prelude::*;

const MIN_SPEED: f32 = 2.5;

struct MovingProp {
    collider: ColliderHandle,
    motion: BodyMotion,
    excluded: u8,
}

pub(super) struct PropImpacts {
    props: Vec<MovingProp>,
    fighters: Vec<[BodyMotion; 15]>,
}

fn other_body(
    game: &Duel,
    pair: &ContactPair,
    collider: ColliderHandle,
) -> Option<RigidBodyHandle> {
    let other = if pair.collider1 == collider {
        pair.collider2
    } else {
        pair.collider1
    };
    game.world.colliders[other].parent()
}

impl PropImpacts {
    pub fn capture(game: &Duel) -> Option<Self> {
        let arena = game.arena.as_ref()?;
        let mut props = Vec::new();
        for (id, handle, collider) in arena.grip_surfaces(&game.world) {
            let object = &arena.definition.objects[usize::from(id - 1)];
            let body = &game.world.bodies[handle];
            if object.kind != ArenaKind::Crate || !body.is_dynamic() || body.is_sleeping() {
                continue;
            }
            let radius = Vector::from(object.half).norm();
            if body.linvel().norm() + radius * body.angvel().norm() < MIN_SPEED {
                continue;
            }
            // Only a fresh impact qualifies. A carried crate can hit someone else,
            // but a sliding contact cannot keep charging the same fighter every tick.
            let mut excluded = 0;
            for &fighter in game.fighter_ids() {
                if [Hand::Left, Hand::Right]
                    .into_iter()
                    .any(|h| game.grips.arena_target(fighter, h) == Some(id))
                {
                    excluded |= 1 << fighter as usize;
                }
            }
            for pair in game
                .world
                .narrow_phase
                .contact_pairs_with(collider)
                .filter(|p| p.has_any_active_contact)
            {
                if let Some(other) = other_body(game, pair, collider)
                    && let Some(slot) = game.fighters.iter().position(|f| f.bodies.contains(&other))
                {
                    excluded |= 1 << slot;
                }
            }
            props.push(MovingProp {
                collider,
                motion: BodyMotion::sample(body),
                excluded,
            });
        }
        if props.is_empty() {
            return None;
        }
        let fighters = game
            .fighters
            .iter()
            .map(|f| f.bodies.map(|h| BodyMotion::sample(&game.world.bodies[h])))
            .collect();
        Some(Self { props, fighters })
    }

    pub fn resolve(&self, game: &Duel, damage: &mut [f32; 8]) {
        for prop in &self.props {
            for pair in game
                .world
                .narrow_phase
                .contact_pairs_with(prop.collider)
                .filter(|p| p.has_any_active_contact)
            {
                let Some(target) = other_body(game, pair, prop.collider) else {
                    continue;
                };
                let Some((i, part)) = game.fighters.iter().enumerate().find_map(|(i, f)| {
                    f.bodies
                        .iter()
                        .position(|h| *h == target)
                        .map(|part| (i, part))
                }) else {
                    continue;
                };
                if prop.excluded & (1 << i) != 0 {
                    continue;
                }
                let first = pair.collider1 == prop.collider;
                for m in &pair.manifolds {
                    let normal = if first { m.data.normal } else { -m.data.normal };
                    let mut work = 0.;
                    for pt in &m.points {
                        let (a, b) = if first {
                            (pt.local_p1, pt.local_p2)
                        } else {
                            (pt.local_p2, pt.local_p1)
                        };
                        let prop_speed = prop.motion.point_velocity(a).dot(&normal);
                        let closing =
                            prop_speed - self.fighters[i][part].point_velocity(b).dot(&normal);
                        if prop_speed >= MIN_SPEED && closing > MIN_SPEED {
                            work += (closing - MIN_SPEED) * pt.data.impulse;
                        }
                    }
                    // Solver impulse reflects mass. Use the largest contact so a
                    // single crate landing across two limbs or a slam scores once.
                    damage[i] = damage[i].max((work * 0.35).min(45.));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BodyPart, FighterId};
    #[test]
    fn a_fast_crate_hit_costs_health_and_a_gentle_touch_does_not() {
        let run = |speed: f32| {
            let mut game = Duel::skyline(crate::PhysicsConfig::default()).unwrap();
            let id = FighterId::First;
            for _ in 0..45 {
                game.step();
            }
            let chest = game.fighters[0].bodies[BodyPart::Chest.index()];
            let mut center = *game.world.bodies[chest].translation();
            center.z += 0.64;
            let prop = game
                .arena
                .as_mut()
                .unwrap()
                .add_test_crate(&mut game.world, center.into());
            game.world.bodies[prop].set_linvel(vector![0., 0., -speed], true);
            let mut lowest = game.vitals(id).health;
            for _ in 0..24 {
                game.step();
                lowest = lowest.min(game.vitals(id).health);
            }
            lowest
        };
        assert_eq!(run(0.25_f32), 100.);
        assert!(run(8.) < 99.);
    }
}
