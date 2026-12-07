use super::Skyline;
use crate::physics::PhysicsWorld;
use rapier3d::prelude::*;

impl Skyline {
    pub(crate) fn reachable_lip(
        &self,
        world: &PhysicsWorld,
        shoulder: Point<Real>,
        palm: Point<Real>,
        span: Real,
        radius: Real,
        unanchored: bool,
    ) -> Option<(Point<Real>, Vector<Real>)> {
        let mut best = None;
        let mut distance = Real::INFINITY;
        for (id, body, _) in self.grip_surfaces(world) {
            let obj = &self.definition.objects[usize::from(id - 1)];
            if !self.is_lip(id) {
                continue;
            }
            let target = &world.bodies[body];
            let a = target.position().inverse_transform_point(&shoulder);
            if (a.y - obj.half[1]).abs() > span {
                continue;
            }
            let hand = target.position().inverse_transform_point(&palm);
            for axis in [0, 2] {
                if a[axis].abs() < obj.half[axis] - radius {
                    continue;
                }
                let along = 2 - axis;
                let mut edge = hand;
                edge[axis] = a[axis].signum() * obj.half[axis];
                edge[along] = edge[along].clamp(-obj.half[along], obj.half[along]);
                edge.y = obj.half[1];
                let reach = span + radius;
                // A sideways swing can put the rim opposite the palm out of reach even
                // when the same rim is close enough directly in front of the shoulder.
                if unanchored
                    && hand.y < edge.y
                    && a.y < edge.y
                    && (edge - a).norm_squared() > reach * reach
                {
                    edge[along] = a[along].clamp(-obj.half[along], obj.half[along]);
                }
                let lip = target.position() * edge;
                if (lip - shoulder).norm() > reach || !self.allows_grip(world, id, lip, radius) {
                    continue;
                }
                let gap = (lip - palm).norm_squared();
                if gap < distance {
                    distance = gap;
                    best = Some((lip, target.velocity_at_point(&lip)));
                }
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sideways_palm_can_aim_at_a_reachable_section_of_the_same_lip() {
        let mut world = PhysicsWorld::new(&crate::PhysicsConfig::default());
        let arena = Skyline::insert(&mut world).unwrap();
        let shoulder = point![0., -0.18, -10.54];
        let radius = 0.07;
        let span = 0.57;
        for side in [-1., 1.] {
            let palm = shoulder + vector![side * 0.48, -0.1, -0.04];
            let (target, _) = arena
                .reachable_lip(&world, shoulder, palm, span, radius, true)
                .expect("part of the roof rim is within this shoulder's reach");
            assert!((target - shoulder).norm() <= span + radius);
            assert!((target.z + 10.).abs() < 1e-5);
            assert!(target.y.abs() < 1e-5);
            // Once one hand bears weight, a lateral impulse on the free arm can peel it off the lip.
            assert!(
                arena
                    .reachable_lip(&world, shoulder, palm, span, radius, false)
                    .is_none()
            );
            let beyond = shoulder - Vector::z() * 0.3;
            assert!(
                arena
                    .reachable_lip(&world, beyond, palm, span, radius, true)
                    .is_none()
            );
        }
    }
}
