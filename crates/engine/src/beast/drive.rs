//! Velocity-level steering, the Rapier equivalent of Gang Beasts' `AlignToVector`.
//!
//! Each drive turns a target direction into an angular-velocity change for a
//! group of bodies treated as rigid about a pivot, capped by a torque budget.
//! Working on velocities rather than raw spring torques keeps light segments
//! stable at a 60 Hz step: a spring torque on a 1 kg forearm explodes, while a
//! capped velocity change cannot overshoot by more than its blend.

use rapier3d::prelude::*;

/// Scalar inertia about the body's own centre: the mean principal moment.
fn own_inertia(rb: &RigidBody) -> Real {
    let i = rb.mass_properties().local_mprops.principal_inertia();
    (i.x + i.y + i.z) / 3.0
}

/// Inertia of `handles` about `pivot` for rotation about unit `axis`.
pub fn inertia_about(
    bodies: &RigidBodySet,
    handles: &[RigidBodyHandle],
    pivot: Point<Real>,
    axis: Vector<Real>,
) -> Real {
    handles
        .iter()
        .map(|h| {
            let rb = &bodies[*h];
            let r = rb.center_of_mass() - pivot;
            let perp = r - axis * r.dot(&axis);
            own_inertia(rb) + rb.mass() * perp.norm_squared()
        })
        .sum()
}

/// Mass-weighted angular velocity of a group about a pivot, which is what the
/// group "feels like" it is rotating at even though each segment wobbles.
pub fn group_angvel(
    bodies: &RigidBodySet,
    handles: &[RigidBodyHandle],
    pivot: Point<Real>,
    pivot_vel: Vector<Real>,
) -> Vector<Real> {
    let mut momentum = Vector::zeros();
    let mut inertia = 0.0;
    for h in handles {
        let rb = &bodies[*h];
        let r = rb.center_of_mass() - pivot;
        momentum += rb.mass() * r.cross(&(rb.linvel() - pivot_vel)) + own_inertia(rb) * rb.angvel();
        inertia += own_inertia(rb) + rb.mass() * r.norm_squared() * (2.0 / 3.0);
    }
    if inertia > 0.0 {
        momentum / inertia
    } else {
        Vector::zeros()
    }
}

/// Rotate `handles` rigidly about `pivot` by `delta_omega` (rad/s), scaling the
/// change down so the angular impulse stays within `max_torque * dt`.
/// Returns the angular impulse actually delivered about the pivot, so callers
/// can push the reaction into a parent body.
pub fn spin_group(
    bodies: &mut RigidBodySet,
    handles: &[RigidBodyHandle],
    pivot: Point<Real>,
    delta_omega: Vector<Real>,
    max_torque: Real,
    dt: Real,
) -> (Vector<Real>, Vector<Real>) {
    let magnitude = delta_omega.norm();
    if magnitude < 1e-6 {
        return (Vector::zeros(), Vector::zeros());
    }
    let axis = delta_omega / magnitude;
    let inertia = inertia_about(bodies, handles, pivot, axis);
    let budget = max_torque * dt;
    let scale = if inertia * magnitude > budget {
        budget / (inertia * magnitude)
    } else {
        1.0
    };
    let dw = delta_omega * scale;
    let mut linear = Vector::zeros();
    for h in handles {
        let rb = &mut bodies[*h];
        let r = rb.center_of_mass() - pivot;
        let dv = dw.cross(&r);
        let i = own_inertia(rb);
        let m = rb.mass();
        rb.apply_impulse(dv * m, true);
        rb.apply_torque_impulse(dw * i, true);
        linear += dv * m;
    }
    (dw * inertia, linear)
}

/// Push the reaction of a [`spin_group`] call into the parent, so internal
/// muscles (spine, shoulders, hips) conserve the body's total momentum.
pub fn react(
    bodies: &mut RigidBodySet,
    parent: RigidBodyHandle,
    pivot: Point<Real>,
    angular: Vector<Real>,
    linear: Vector<Real>,
) {
    let rb = &mut bodies[parent];
    // Applied at the pivot, the linear reaction adds no moment about it, so the
    // couple below makes the parent's angular change about the pivot exactly
    // the opposite of the child group's.
    rb.apply_impulse_at_point(-linear, pivot, true);
    rb.apply_torque_impulse(-angular, true);
}

/// The rotation that takes unit `from` onto unit `to`, as axis × angle.
pub fn rotation_error(from: Vector<Real>, to: Vector<Real>) -> Vector<Real> {
    let cross = from.cross(&to);
    let sin = cross.norm();
    let cos = from.dot(&to).clamp(-1.0, 1.0);
    if sin < 1e-6 {
        if cos > 0.0 {
            return Vector::zeros();
        }
        // Opposite directions: any perpendicular axis works.
        let helper = if from.x.abs() < 0.9 {
            Vector::x()
        } else {
            Vector::z()
        };
        return from.cross(&helper).normalize() * std::f32::consts::PI;
    }
    cross / sin * sin.atan2(cos)
}

/// Steer a chain so its `axis` (world vector from the pivot to the chain's tip)
/// points at `target`. The change is taken relative to `reference_omega` (the
/// parent's spin), damped by `blend`, and capped by `max_torque`.
#[allow(clippy::too_many_arguments)]
pub fn align_chain(
    bodies: &mut RigidBodySet,
    chain: &[RigidBodyHandle],
    parent: Option<RigidBodyHandle>,
    pivot: Point<Real>,
    current: Vector<Real>,
    target: Vector<Real>,
    rate: Real,
    max_torque: Real,
    dt: Real,
) {
    let error = rotation_error(current, target);
    let (reference_omega, pivot_vel) = match parent {
        Some(p) => {
            let rb = &bodies[p];
            (*rb.angvel(), rb.velocity_at_point(&pivot))
        }
        None => (Vector::zeros(), Vector::zeros()),
    };
    let omega = group_angvel(bodies, chain, pivot, pivot_vel) - reference_omega;
    // Only swing components: twist about the limb's own axis is left to the
    // joint limits so arms do not corkscrew.
    let swing = |v: Vector<Real>| v - current * v.dot(&current);
    let desired = error * rate;
    let delta = swing(desired - omega) * 0.6;
    let (angular, linear) = spin_group(bodies, chain, pivot, delta, max_torque, dt);
    if let Some(p) = parent {
        react(bodies, p, pivot, angular, linear);
    }
}
