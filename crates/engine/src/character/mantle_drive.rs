use super::{BodyPart, CharacterDefinition};
use crate::{TICK_SECONDS, arena::Landing, combat::MantleTuning, physics::PhysicsWorld};
use rapier3d::prelude::*;

pub(super) fn drive(
    world: &mut PhysicsWorld,
    bodies: &[RigidBodyHandle; 15],
    landing: &Landing,
    crossing: bool,
    cap: f32,
    tuning: MantleTuning,
    gravity_y: f32,
) {
    let hip = &world.bodies[bodies[BodyPart::Pelvis.index()]];
    let (depth, height) = if crossing {
        (0.78, 0.18)
    } else {
        (-0.32, 0.45)
    };
    let target = landing.edge + landing.lateral + landing.inward * depth + Vector::y() * height;
    let velocity = ((target - hip.center_of_mass()) * 5.).cap_magnitude(tuning.speed_m_s);
    let mass: f32 = bodies.iter().map(|&h| world.bodies[h].mass()).sum();
    let force = ((velocity - hip.linvel()) * 8. - Vector::y() * gravity_y) * mass;
    let impulse = force.cap_magnitude(cap) * TICK_SECONDS;
    let head = &world.bodies[bodies[BodyPart::Head.index()]];
    let head_offset = head.center_of_mass() - landing.edge;
    let head_bottom = world.colliders[head.colliders()[0]].compute_aabb().mins.y;
    let sweep_shins = crossing
        && head_offset.dot(&landing.inward) > 0.
        && head_offset.y > 0.
        && head_bottom < landing.edge.y + 0.02
        && head.center_of_mass().y < hip.center_of_mass().y;
    // Load the torso while rising. Once it clears the rim, bring the shins inward
    // so the body can transfer weight off the anchored hand onto the roof.
    let shares = if crossing {
        [0.45, 0.15, 0.2, 0.2]
    } else {
        [0.75, 0.25, 0., 0.]
    };
    for (part, share) in [
        BodyPart::Pelvis,
        BodyPart::Chest,
        BodyPart::LeftShin,
        BodyPart::RightShin,
    ]
    .into_iter()
    .zip(shares)
    {
        let body = &mut world.bodies[bodies[part.index()]];
        // An inverted climber can balance on its head while its feet still hang
        // outside. Use each shin's share to swing it onto the checked landing.
        let drive = if sweep_shins && matches!(part, BodyPart::LeftShin | BodyPart::RightShin) {
            let offset = target + Vector::y() * 0.48 - body.center_of_mass();
            let desired =
                (landing.inward * offset.dot(&landing.inward) + Vector::y() * offset.y) * 5.;
            ((desired.cap_magnitude(tuning.speed_m_s) - body.linvel()) * 8. * mass)
                .cap_magnitude(cap)
                * TICK_SECONDS
        } else {
            impulse
        };
        body.apply_impulse(drive * share, true);
    }
}

pub(super) fn brace_feet(
    world: &mut PhysicsWorld,
    bodies: &[RigidBodyHandle; 15],
    landing: &Landing,
    tuning: MantleTuning,
) -> [bool; 2] {
    let mut reaching = [false; 2];
    let surface = world.bodies[landing.body].colliders()[0];
    for (side, (part, shin)) in [
        (BodyPart::LeftFoot, BodyPart::LeftShin),
        (BodyPart::RightFoot, BodyPart::RightShin),
    ]
    .into_iter()
    .enumerate()
    {
        let foot = bodies[part.index()];
        let sole = &world.colliders[world.bodies[foot].colliders()[0]];
        let wall = &world.colliders[surface];
        let Ok(Some(contact)) = rapier3d::parry::query::contact(
            sole.position(),
            sole.shape(),
            wall.position(),
            wall.shape(),
            tuning.foot_reach_m,
        ) else {
            continue;
        };
        if contact.normal1.dot(&landing.inward) < 0.75 {
            continue;
        }
        reaching[side] = true;
        let normal = *contact.normal1;
        let relative = world.bodies[foot].velocity_at_point(&contact.point1)
            - world.bodies[landing.body].velocity_at_point(&contact.point2);
        let speed = (0.45 + 5. * contact.dist.max(0.)).min(1.5);
        let lower_leg_mass = world.bodies[foot].mass() + world.bodies[bodies[shin.index()]].mass();
        let push = ((speed - relative.dot(&normal)) * lower_leg_mass)
            .clamp(0., tuning.foot_brace_force_n * TICK_SECONDS);
        // Extending a leg is internal work. Only Rapier's actual contact and friction
        // with the wall can support the fighter; an outstretched foot cannot lift it in air.
        let impulse = normal * push;
        world.bodies[foot].apply_impulse_at_point(impulse, contact.point1, true);
        world.bodies[bodies[BodyPart::Pelvis.index()]].apply_impulse_at_point(
            -impulse,
            contact.point1,
            true,
        );
    }
    reaching
}

pub(super) fn handstand(
    world: &mut PhysicsWorld,
    bodies: &[RigidBodyHandle; 15],
    landing: &Landing,
    crossing: bool,
    cap: f32,
    tuning: MantleTuning,
    gravity_y: f32,
) {
    let mass: f32 = bodies.iter().map(|&h| world.bodies[h].mass()).sum();
    let edge = landing.edge + landing.lateral;
    // Bring the legs up outside the wall first. Their inward swing then pivots the
    // body around the existing hand joint until the player chooses to release it.
    let (hip_depth, shin_depth) = if crossing {
        (0.22, 0.75)
    } else {
        (-0.40, -0.66)
    };
    for (part, depth, height, share) in [
        (BodyPart::Pelvis, hip_depth, 0.55, 0.4),
        (BodyPart::LeftShin, shin_depth, 0.88, 0.3),
        (BodyPart::RightShin, shin_depth, 0.88, 0.3),
    ] {
        let body = &world.bodies[bodies[part.index()]];
        let goal = edge + landing.inward * depth + Vector::y() * height;
        let target_velocity = world.bodies[landing.body].velocity_at_point(&goal)
            + ((goal - body.center_of_mass()) * 5.).cap_magnitude(tuning.speed_m_s);
        let force = ((target_velocity - body.linvel()) * 8. - Vector::y() * gravity_y) * mass;
        world.bodies[bodies[part.index()]]
            .apply_impulse(force.cap_magnitude(cap) * (share * TICK_SECONDS), true);
    }
}

pub(super) fn tuck(
    definition: &CharacterDefinition,
    targets: &mut [Rotation<Real>; 14],
    bracing: [bool; 2],
    braced_feet: [bool; 2],
) {
    use BodyPart::*;
    for (index, joint) in definition.joints.iter().enumerate() {
        let pitch: f32 = match joint.child {
            LeftThigh | RightThigh => 1.1,
            LeftShin if braced_feet[0] => -1.3,
            RightShin if braced_feet[1] => -1.3,
            LeftShin | RightShin => -1.8,
            LeftUpperArm if bracing[0] => 1.3,
            RightUpperArm if bracing[1] => 1.3,
            LeftForearm if bracing[0] => 1.8,
            RightForearm if bracing[1] => 1.8,
            _ => continue,
        };
        let [min, max] = joint.angular_limits[0];
        targets[index] = Rotation::from_euler_angles(pitch.clamp(min, max), 0., 0.);
    }
}
