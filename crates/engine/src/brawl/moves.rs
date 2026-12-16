//! Head and leg strikes share the same contact and recovery boundaries.
//! Their drives act on the rig before solve, so a miss cannot deal damage.

use super::*;

#[derive(Clone, Copy)]
pub(super) struct Move {
    pub source: StrikeSource,
    pub id: u64,
    pub age: u16,
    pub windup: u16,
    end: u16,
    recovery: u16,
    dive: bool,
    charging: bool,
    charge: u16,
}

impl Move {
    fn new(source: StrikeSource, id: u64) -> Self {
        // The visible lean and return in the controller footage are distinct
        // from the short interval in which a collision counts as a hit.
        let (windup, strike, recovery) = match source {
            StrikeSource::Headbutt => (10, 12, 17),
            StrikeSource::Kick => (6, 11, 14),
            StrikeSource::Dropkick => (3, 29, 23),
            _ => unreachable!("hand strikes use their own timing"),
        };
        Self {
            source,
            id,
            age: 0,
            windup,
            end: windup + strike,
            recovery,
            dive: false,
            charging: false,
            charge: 0,
        }
    }
    // A grounded swing winds through the spine and neck, then relaxes.
    // The dive rotates the free body instead and never uses this posture.
    pub fn pitch(self) -> f32 {
        if self.source != StrikeSource::Headbutt || self.dive {
            return 0.;
        }
        if self.age < self.windup {
            -0.57 * (f32::from(self.age + 1) / 6.).min(1.)
        } else {
            0.62 * (1. - f32::from((self.age - self.windup).saturating_sub(5)) / 9.).max(0.)
        }
    }
    pub fn striking(self) -> bool {
        self.age >= self.windup && self.age < self.end
    }
    pub fn accepts(self, part: BodyPart) -> bool {
        self.striking()
            && match self.source {
                StrikeSource::Headbutt => part == BodyPart::Head,
                StrikeSource::Dropkick => matches!(
                    part,
                    BodyPart::LeftShin
                        | BodyPart::RightShin
                        | BodyPart::RightFoot
                        | BodyPart::LeftFoot
                        | BodyPart::Pelvis
                ),
                StrikeSource::Kick => matches!(part, BodyPart::RightShin | BodyPart::RightFoot),
                _ => false,
            }
    }
    pub fn power(self) -> f32 {
        match self.source {
            StrikeSource::Headbutt if self.dive => 1.55,
            StrikeSource::Headbutt if self.charge == 9 => 1.3 * 1.35,
            StrikeSource::Headbutt => 1.3,
            StrikeSource::Kick => 0.85,
            StrikeSource::Dropkick => 1.65,
            _ => 1.,
        }
    }
}

impl Fighter {
    fn dropkick(&mut self, world: &mut PhysicsWorld, launch: bool) {
        let forward = self.beast.forward();
        let hip = self.beast.part(BodyPart::Pelvis);
        if launch {
            // Retract the rolling support before rotating. Leaving it active
            // catches the roof before the back lands and stands the fighter up.
            self.beast.knock_down(world);
            let center = self.beast.center_of_mass(world);
            let pitch = forward.cross(&Vector::y());
            crate::beast::drive::spin_group(
                &mut world.bodies,
                &self.beast.body.parts,
                center,
                pitch * 4.,
                1600.,
                crate::TICK_SECONDS,
            );
        }
        for foot in [BodyPart::LeftFoot, BodyPart::RightFoot] {
            let leg = self.beast.part(foot);
            let offset = world.bodies[leg].center_of_mass() - world.bodies[hip].center_of_mass();
            let relative = world.bodies[leg].linvel() - world.bodies[hip].linvel();
            let desired = (forward * 0.46 - offset) * 22.;
            let push = ((desired - relative) * world.bodies[leg].mass()).cap_magnitude(5.);
            world.bodies[leg].apply_impulse(push, true);
            world.bodies[hip].apply_impulse(-push, true);
        }
    }

    pub(super) fn advance_move(&mut self) {
        if let Some(m) = &mut self.active_move {
            // A second press before contact can hold the backswing briefly.
            // Releasing early continues the original attack, never a second hit.
            if m.charging && self.headbutt && m.age + 1 == m.windup && m.charge < 9 {
                m.charge += 1;
                return;
            }
            m.age += 1;
            if m.age >= m.end + m.recovery {
                self.active_move = None;
            }
        }
    }

    pub(super) fn drive_move(&mut self, world: &mut PhysicsWorld) {
        let Some(m) = self.active_move else {
            return;
        };
        if m.age >= m.end {
            return;
        }
        if m.dive {
            if m.age == m.windup {
                // Only an intentional jump can turn a nod into a forward dive.
                // The angular drive rotates about the free centre of mass.
                self.beast.knock_down(world);
                let center = self.beast.center_of_mass(world);
                let axis = Vector::y().cross(&self.beast.forward());
                crate::beast::drive::spin_group(
                    &mut world.bodies,
                    &self.beast.body.parts,
                    center,
                    axis * 4.3,
                    1600.,
                    crate::TICK_SECONDS,
                );
            }
            return;
        }
        if m.source == StrikeSource::Dropkick {
            if m.striking() {
                self.dropkick(world, m.age == m.windup);
            }
            return;
        }
        let forward = self.beast.forward();
        let head = self.beast.part(BodyPart::Head);
        let chest = self.beast.part(BodyPart::Chest);
        let pelvis = self.beast.part(BodyPart::Pelvis);
        let foot = self.beast.part(BodyPart::RightFoot);
        let planted = self.beast.grounded;
        if m.source == StrikeSource::Headbutt && m.striking() {
            // The head leads a short step. Continuing to push against the pelvis
            // after the neck reaches its limit turns a standing miss into a dive.
            if planted && m.age == m.windup {
                for &part in self.beast.body.parts.iter().chain([&self.beast.body.ball]) {
                    let rb = &mut world.bodies[part];
                    rb.apply_impulse(forward * rb.mass() * 3.95, true);
                }
            }
            let extension = (world.bodies[head].center_of_mass()
                - world.bodies[pelvis].center_of_mass())
            .dot(&forward);
            if extension > 0.31 || m.age >= m.windup + 6 {
                return;
            }
        }
        let (tip, brace, axis, speed, cap) = match m.source {
            StrikeSource::Headbutt if !m.striking() => (head, chest, -forward, 2.3, 5.0),
            StrikeSource::Headbutt => (head, pelvis, forward - Vector::y() * 0.08, 5.2, 12.0),
            StrikeSource::Kick if !m.striking() => {
                (foot, pelvis, Vector::y() - forward * 0.25, 2.5, 2.5)
            }
            StrikeSource::Kick => (foot, pelvis, forward + Vector::y() * 0.30, 8., 6.0),
            _ => return,
        };
        // Only a grounded push can move the whole fighter. The limb and brace
        // receive opposite impulses so flailing in midair cannot add momentum.
        if planted && m.source == StrikeSource::Kick && m.age == m.windup {
            for &part in self.beast.body.parts.iter().chain([&self.beast.body.ball]) {
                let rb = &mut world.bodies[part];
                rb.apply_impulse(forward * rb.mass() * 2.85, true);
            }
        }
        let dir = axis.normalize();
        let relative = world.bodies[tip].linvel() - world.bodies[brace].linvel();
        let impulse =
            dir * ((speed - relative.dot(&dir)) * world.bodies[tip].mass()).clamp(0., cap);
        world.bodies[tip].apply_impulse(impulse, true);
        world.bodies[brace].apply_impulse(-impulse, true);
    }
}

impl Duel {
    pub(super) fn begin_move(&mut self, who: FighterId, source: StrikeSource) {
        if !self.accepts_input(who) {
            return;
        }
        let f = &mut self.fighters[who as usize];
        if let Some(m) = &mut f.active_move {
            if source == StrikeSource::Headbutt && m.source == source && m.age < m.windup && !m.dive
            {
                m.charging = true;
            }
            return;
        }
        if !f.beast.is_upright()
            || f.hands
                .iter()
                .any(|a| matches!(a.phase, HandPhase::Strike | HandPhase::WindUp))
        {
            return;
        }
        let mut attack = Move::new(source, self.next_attack);
        if source == StrikeSource::Headbutt
            && (f.jump_pressed || (f.jump && f.beast.stance == Stance::Airborne))
        {
            attack.dive = true;
            attack.windup = 3;
            attack.end = attack.windup + 32;
        }
        f.active_move = Some(attack);
        self.next_attack += 1;
    }
}
