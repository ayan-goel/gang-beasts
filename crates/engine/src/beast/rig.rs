//! The beast's physical body: fifteen collider-only segments plus a hidden
//! locomotion ball under the hips.
//!
//! Gang Beasts' characters are spheres and capsules with stubby, footless legs
//! because an invisible sphere rolled under the hips carries and balances them
//! (Gang Beasts wiki, "Beasts"; the shipped `RunCycleRotateBall` method). We keep
//! the repository's fifteen `BodyPart` slots so snapshots and renderers stay
//! compatible: hands and feet are small rounded nubs at the ends of the limbs.

use crate::BodyPart;
use crate::physics::PhysicsWorld;
use rapier3d::prelude::*;

/// Authored standing pose with the ground at y = 0 and the beast facing -Z.
pub struct Segment {
    pub part: BodyPart,
    pub mass: f32,
    pub center: [f32; 3],
    pub shape: Shape,
}

#[derive(Clone, Copy)]
pub enum Shape {
    Sphere(f32),
    /// Vertical capsule: half height of the cylinder, then radius.
    Capsule(f32, f32),
}

pub struct Link {
    pub parent: BodyPart,
    pub child: BodyPart,
    pub anchor: [f32; 3],
    /// Swing/twist limits about the parent's X, Y, Z axes; `None` welds the pair.
    pub limits: Option<[[f32; 2]; 3]>,
}

const fn seg(part: BodyPart, mass: f32, center: [f32; 3], shape: Shape) -> Segment {
    Segment {
        part,
        mass,
        center,
        shape,
    }
}

/// Chunky proportions: a 0.4 m head over a broad bean-shaped trunk, short arms
/// ending in mitten nubs, and legs about a quarter of standing height.
pub const SEGMENTS: [Segment; 15] = [
    seg(BodyPart::Head, 5.0, [0.0, 1.24, 0.0], Shape::Sphere(0.20)),
    seg(
        BodyPart::Chest,
        12.0,
        [0.0, 0.88, 0.0],
        Shape::Capsule(0.10, 0.20),
    ),
    seg(
        BodyPart::Pelvis,
        8.0,
        [0.0, 0.58, 0.0],
        Shape::Capsule(0.04, 0.18),
    ),
    seg(
        BodyPart::LeftUpperArm,
        1.3,
        [-0.27, 0.91, 0.0],
        Shape::Capsule(0.07, 0.07),
    ),
    seg(
        BodyPart::RightUpperArm,
        1.3,
        [0.27, 0.91, 0.0],
        Shape::Capsule(0.07, 0.07),
    ),
    seg(
        BodyPart::LeftForearm,
        1.0,
        [-0.27, 0.74, 0.0],
        Shape::Capsule(0.06, 0.065),
    ),
    seg(
        BodyPart::RightForearm,
        1.0,
        [0.27, 0.74, 0.0],
        Shape::Capsule(0.06, 0.065),
    ),
    seg(
        BodyPart::LeftHand,
        0.6,
        [-0.27, 0.60, 0.0],
        Shape::Sphere(0.08),
    ),
    seg(
        BodyPart::RightHand,
        0.6,
        [0.27, 0.60, 0.0],
        Shape::Sphere(0.08),
    ),
    seg(
        BodyPart::LeftThigh,
        2.4,
        [-0.10, 0.42, 0.0],
        Shape::Capsule(0.05, 0.09),
    ),
    seg(
        BodyPart::RightThigh,
        2.4,
        [0.10, 0.42, 0.0],
        Shape::Capsule(0.05, 0.09),
    ),
    seg(
        BodyPart::LeftShin,
        1.6,
        [-0.10, 0.26, 0.0],
        Shape::Capsule(0.04, 0.08),
    ),
    seg(
        BodyPart::RightShin,
        1.6,
        [0.10, 0.26, 0.0],
        Shape::Capsule(0.04, 0.08),
    ),
    seg(
        BodyPart::LeftFoot,
        0.7,
        [-0.10, 0.12, 0.0],
        Shape::Sphere(0.08),
    ),
    seg(
        BodyPart::RightFoot,
        0.7,
        [0.10, 0.12, 0.0],
        Shape::Sphere(0.08),
    ),
];

const fn link(
    parent: BodyPart,
    child: BodyPart,
    anchor: [f32; 3],
    limits: Option<[[f32; 2]; 3]>,
) -> Link {
    Link {
        parent,
        child,
        anchor,
        limits,
    }
}

const SHOULDER: [[f32; 2]; 3] = [[-3.0, 3.0], [-1.4, 1.4], [-2.2, 2.2]];
const ELBOW: [[f32; 2]; 3] = [[-0.1, 2.5], [-0.3, 0.3], [-0.3, 0.3]];
const HIP: [[f32; 2]; 3] = [[-1.0, 1.9], [-0.5, 0.5], [-0.7, 0.7]];
const KNEE: [[f32; 2]; 3] = [[-2.2, 0.1], [-0.1, 0.1], [-0.1, 0.1]];

pub const LINKS: [Link; 14] = [
    link(
        BodyPart::Chest,
        BodyPart::Head,
        [0.0, 1.06, 0.0],
        Some([[-0.6, 0.6], [-0.7, 0.7], [-0.5, 0.5]]),
    ),
    link(
        BodyPart::Pelvis,
        BodyPart::Chest,
        [0.0, 0.70, 0.0],
        Some([[-0.7, 0.7], [-0.6, 0.6], [-0.5, 0.5]]),
    ),
    link(
        BodyPart::Chest,
        BodyPart::LeftUpperArm,
        [-0.24, 1.00, 0.0],
        Some(SHOULDER),
    ),
    link(
        BodyPart::Chest,
        BodyPart::RightUpperArm,
        [0.24, 1.00, 0.0],
        Some(SHOULDER),
    ),
    link(
        BodyPart::LeftUpperArm,
        BodyPart::LeftForearm,
        [-0.27, 0.82, 0.0],
        Some(ELBOW),
    ),
    link(
        BodyPart::RightUpperArm,
        BodyPart::RightForearm,
        [0.27, 0.82, 0.0],
        Some(ELBOW),
    ),
    link(
        BodyPart::LeftForearm,
        BodyPart::LeftHand,
        [-0.27, 0.64, 0.0],
        None,
    ),
    link(
        BodyPart::RightForearm,
        BodyPart::RightHand,
        [0.27, 0.64, 0.0],
        None,
    ),
    link(
        BodyPart::Pelvis,
        BodyPart::LeftThigh,
        [-0.10, 0.50, 0.0],
        Some(HIP),
    ),
    link(
        BodyPart::Pelvis,
        BodyPart::RightThigh,
        [0.10, 0.50, 0.0],
        Some(HIP),
    ),
    link(
        BodyPart::LeftThigh,
        BodyPart::LeftShin,
        [-0.10, 0.33, 0.0],
        Some(KNEE),
    ),
    link(
        BodyPart::RightThigh,
        BodyPart::RightShin,
        [0.10, 0.33, 0.0],
        Some(KNEE),
    ),
    link(
        BodyPart::LeftShin,
        BodyPart::LeftFoot,
        [-0.10, 0.17, 0.0],
        None,
    ),
    link(
        BodyPart::RightShin,
        BodyPart::RightFoot,
        [0.10, 0.17, 0.0],
        None,
    ),
];

/// World offset from the pelvis center to the ball center when standing.
pub const BALL_DROP_M: f32 = 0.41;

/// Collision membership: one bit per fighter slot; world geometry uses the
/// remaining bits. A fighter's parts ignore each other, which keeps arms from
/// snagging on their own trunk during punches and lifts.
pub fn fighter_groups(slot: usize) -> InteractionGroups {
    let own = Group::from_bits_truncate(1 << slot);
    InteractionGroups::new(own, Group::ALL ^ own)
}

/// Static level geometry. Arenas must put their floors and walls in this group
/// (and only this group) so upright legs can pass over them.
pub const WORLD: Group = Group::GROUP_17;

pub fn world_groups() -> InteractionGroups {
    InteractionGroups::new(WORLD, Group::ALL)
}

/// While the ball carries the beast its legs are dressing: letting them touch
/// the floor makes a striding stub catch and trip the beast mid-run. Once it
/// topples they collide normally so the body lies on them.
pub fn leg_groups(slot: usize, upright: bool) -> InteractionGroups {
    let own = Group::from_bits_truncate(1 << slot);
    let filter = if upright {
        Group::ALL ^ own ^ WORLD
    } else {
        Group::ALL ^ own
    };
    InteractionGroups::new(own, filter)
}

pub fn is_leg(part: BodyPart) -> bool {
    matches!(
        part,
        BodyPart::LeftThigh
            | BodyPart::RightThigh
            | BodyPart::LeftShin
            | BodyPart::RightShin
            | BodyPart::LeftFoot
            | BodyPart::RightFoot
    )
}

/// Legs only dress the ball: if they grip the floor they snag mid-stride and
/// trip the beast, which Gang Beasts' ball design exists to prevent.
fn limb_friction(part: BodyPart) -> f32 {
    match part {
        BodyPart::LeftThigh
        | BodyPart::RightThigh
        | BodyPart::LeftShin
        | BodyPart::RightShin
        | BodyPart::LeftFoot
        | BodyPart::RightFoot => 0.1,
        _ => 0.6,
    }
}

pub struct Body {
    pub parts: [RigidBodyHandle; 15],
    pub links: [ImpulseJointHandle; 14],
    pub ball: RigidBodyHandle,
    pub ball_collider: ColliderHandle,
    pub suspension: ImpulseJointHandle,
    pub colliders: [ColliderHandle; 15],
}

pub fn insert(
    world: &mut PhysicsWorld,
    slot: usize,
    feet: [f32; 3],
    yaw: f32,
    ball: &super::tuning::BallTuning,
) -> Body {
    let heading = Rotation::from_axis_angle(&Vector::y_axis(), yaw);
    let origin = Vector::from(feet);
    let groups = fighter_groups(slot);
    let mut colliders = [ColliderHandle::invalid(); 15];
    let parts = std::array::from_fn(|i| {
        let s = &SEGMENTS[i];
        let at = origin + heading * Vector::from(s.center);
        let handle = world.bodies.insert(
            RigidBodyBuilder::dynamic()
                .position(Isometry::from_parts(at.into(), heading))
                // Light air drag tames the erratic flailing Boneloaf also
                // tuned out with per-character drag (0.2.4 / 0.5.2 notes).
                .linear_damping(0.05)
                .angular_damping(0.6),
        );
        let builder = match s.shape {
            Shape::Sphere(r) => ColliderBuilder::ball(r),
            Shape::Capsule(h, r) => ColliderBuilder::capsule_y(h, r),
        };
        colliders[i] = world.colliders.insert_with_parent(
            builder
                .mass(s.mass)
                .friction(limb_friction(s.part))
                .restitution(0.0)
                .collision_groups(if is_leg(s.part) {
                    leg_groups(slot, true)
                } else {
                    groups
                })
                .active_events(ActiveEvents::CONTACT_FORCE_EVENTS),
            handle,
            &mut world.bodies,
        );
        if matches!(
            s.part,
            BodyPart::LeftHand | BodyPart::RightHand | BodyPart::Head
        ) {
            world.track_fast_body(handle, 0.08);
        }
        handle
    });
    let links = std::array::from_fn(|i| {
        let l = &LINKS[i];
        let parent = &SEGMENTS[l.parent.index()];
        let child = &SEGMENTS[l.child.index()];
        let mut locked = JointAxesMask::LOCKED_SPHERICAL_AXES;
        if l.limits.is_none() {
            locked = JointAxesMask::LOCKED_FIXED_AXES;
        }
        let mut b = GenericJointBuilder::new(locked)
            .local_anchor1(Point::from(
                Vector::from(l.anchor) - Vector::from(parent.center),
            ))
            .local_anchor2(Point::from(
                Vector::from(l.anchor) - Vector::from(child.center),
            ))
            .contacts_enabled(false);
        if let Some(limits) = l.limits {
            for (axis, range) in [JointAxis::AngX, JointAxis::AngY, JointAxis::AngZ]
                .into_iter()
                .zip(limits)
            {
                b = b.limits(axis, range);
            }
        }
        world
            .impulse_joints
            .insert(parts[l.parent.index()], parts[l.child.index()], b, true)
    });

    // The ball hangs on a vertical suspension under the pelvis: locked laterally
    // so its traction moves the body, sprung vertically so landings and crouches
    // compress it, and free to spin so it can roll.
    let pelvis_center = Vector::from(SEGMENTS[BodyPart::Pelvis.index()].center);
    let ball_center = origin + heading * (pelvis_center - Vector::y() * BALL_DROP_M);
    let ball_body = world.bodies.insert(
        RigidBodyBuilder::dynamic()
            .position(Isometry::from_parts(ball_center.into(), heading))
            .angular_damping(0.0),
    );
    let ball_collider = world.colliders.insert_with_parent(
        // A huge spin inertia turns the ball into a treadmill: contact
        // friction cannot spin it to match the body's speed, so the spin we set
        // is what the ground sees and friction (up to mu * weight) does the
        // driving. With a real 3 kg ball's inertia the ball just free-wheels.
        ColliderBuilder::ball(ball.radius_m)
            .mass_properties(MassProperties::new(
                Point::origin(),
                ball.mass_kg,
                Vector::repeat(ball.spin_inertia_kg_m2),
            ))
            .friction(ball.friction)
            .friction_combine_rule(CoefficientCombineRule::Max)
            .restitution(0.0)
            .collision_groups(groups),
        ball_body,
        &mut world.bodies,
    );
    let total_mass: f32 = SEGMENTS.iter().map(|s| s.mass).sum::<f32>() + ball.mass_kg;
    let preload = total_mass * 9.81 / ball.suspension_stiffness_n_per_m;
    let suspension = world.impulse_joints.insert(
        parts[BodyPart::Pelvis.index()],
        ball_body,
        GenericJointBuilder::new(JointAxesMask::LIN_X | JointAxesMask::LIN_Z)
            .local_anchor1(point![0.0, -BALL_DROP_M, 0.0])
            .local_anchor2(Point::origin())
            .limits(JointAxis::LinY, [-0.06, 0.32])
            .motor_model(JointAxis::LinY, MotorModel::ForceBased)
            // Pre-load the spring by the beast's static sag so standing height
            // matches the authored pose instead of sinking 3 cm.
            .motor_position(
                JointAxis::LinY,
                -preload,
                ball.suspension_stiffness_n_per_m,
                ball.suspension_damping_n_s_per_m,
            )
            .contacts_enabled(false),
        true,
    );
    Body {
        parts,
        links,
        ball: ball_body,
        ball_collider,
        suspension,
        colliders,
    }
}
