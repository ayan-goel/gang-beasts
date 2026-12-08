use super::{Duel, FighterId};
use crate::{BodyPart, Consciousness, Hand, HandPhase};
use rapier3d::prelude::*;

impl Duel {
    /// Carry each targeted striking fist toward the opponent it aimed at.
    ///
    /// Runs after controllers publish motor targets and before the shared solve.
    /// The chest receives the equal and opposite impulse, so a punch adds no net
    /// momentum to the attacker; the recoil is what a real jab costs in balance.
    /// Damage still requires a qualifying physical contact in `duel_contacts`.
    pub(super) fn drive_punches(&mut self) {
        for &id in self.fighter_ids() {
            let i = id as usize;
            if self.vitals[i].phase != Consciousness::Active {
                continue;
            }
            // Both hands held with Lift is a two-handed pickup. Preserve its approach
            // path while allowing a free hand to aim high beside an existing grip.
            let pickup = [Hand::Left, Hand::Right]
                .into_iter()
                .all(|hand| self.fighters[i].hands.held(hand) && !self.grips.attached(id, hand));
            let aim_high = self.lifting[i] && !pickup;
            for hand in [Hand::Left, Hand::Right] {
                let fighter = &self.fighters[i];
                if fighter.hands.state(hand).phase != HandPhase::Strike {
                    continue;
                }
                let drive = fighter.hands.tuning.drive;
                let chest = fighter.bodies[BodyPart::Chest.index()];
                let shoulder = self.shoulder(id, hand);
                let target = match fighter.aim[hand as usize] {
                    Some(aim) if aim.rear => {
                        let foe = &self.fighters[aim.fighter as usize];
                        self.world.bodies[foe.bodies[aim.region.index()]].position()
                            * aim.local_point
                    }
                    Some(aim) => {
                        let foe = &self.fighters[aim.fighter as usize];
                        let head =
                            *self.world.bodies[foe.bodies[BodyPart::Head.index()]].center_of_mass();
                        // Shoulders line up with the defender's arms, so a straight or
                        // surface-point jab at the chest met the hanging upper arm first.
                        // The head sits above both arms: drive there whenever it is
                        // within reach, otherwise at the selected surface point.
                        // At close range a normal swing aims for the chest. Holding
                        // Lift keeps the fist aimed high even in a clinch.
                        let span = (head - shoulder).norm();
                        if (aim_high && span <= drive.head_reach_m)
                            || (drive.head_minimum_m..=drive.head_reach_m).contains(&span)
                        {
                            head
                        } else if span < drive.head_minimum_m {
                            // Chest to chest: drive at the sternum on the centerline,
                            // between the defender's arms, rather than a side surface.
                            let chest = *self.world.bodies[foe.bodies[BodyPart::Chest.index()]]
                                .center_of_mass();
                            let toward = vector![shoulder.x - chest.x, 0., shoulder.z - chest.z]
                                .try_normalize(1e-3)
                                .unwrap_or(Vector::zeros());
                            chest + toward * 0.16 + Vector::y() * 0.1
                        } else {
                            let body = &self.world.bodies[foe.bodies[aim.region.index()]];
                            body.position() * aim.local_point
                        }
                    }
                    // High punches still rise when the opponent steps out of reach.
                    None if aim_high || fighter.walking.crouching_tiger => {
                        shoulder + self.level_forward(id) * 0.5 + Vector::y() * 0.35
                    }
                    None => continue,
                };
                let rear = fighter.aim[hand as usize].is_some_and(|aim| aim.rear);
                let part = if rear { hand.parts()[1] } else { hand.body() };
                let fist = fighter.bodies[part.index()];
                let body = &self.world.bodies[fist];
                let mut reach = target - body.center_of_mass();
                if !rear && (aim_high || fighter.walking.crouching_tiger) {
                    reach.y = reach.y.max(0.6 * reach.x.hypot(reach.z));
                }
                let Some(dir) = reach.try_normalize(1e-3) else {
                    continue;
                };
                // Add speed toward the target only; never brake a fist already moving
                // faster, so contact speed reflects the swing rather than the assist.
                let closing = body.linvel().dot(&dir);
                let strength = fighter.hands.punch_strength(hand);
                let impulse = (body.mass() * (drive.speed_m_s * strength - closing))
                    .clamp(0., drive.impulse_cap_n_s * strength);
                if impulse == 0. {
                    continue;
                }
                self.world.bodies[fist].apply_impulse(dir * impulse, true);
                // Brace through planted feet when there are any, as a real punch
                // pushes off the floor; pushing the chest back instead shortened
                // reach and rocked the puncher. Unsupported punches recoil the chest.
                let feet = fighter.walking.state.feet;
                let planted = [BodyPart::LeftFoot, BodyPart::RightFoot]
                    .into_iter()
                    .zip(feet)
                    .filter(|(_, down)| *down)
                    .map(|(part, _)| fighter.bodies[part.index()])
                    .collect::<Vec<_>>();
                if planted.is_empty() {
                    self.world.bodies[chest].apply_impulse(-dir * impulse, true);
                } else {
                    let share = impulse / planted.len() as f32;
                    for foot in planted {
                        self.world.bodies[foot].apply_impulse(-dir * share, true);
                    }
                }
            }
        }
    }

    /// Lunge the trunk forward during a headbutt's opening strike ticks.
    ///
    /// Head, chest and pelvis share a capped velocity change along the flattened
    /// facing, braced through planted feet like a step. Without footing there is
    /// nothing to push off, so an airborne headbutt gets no lunge.
    pub(super) fn drive_headbutts(&mut self) {
        for &id in self.fighter_ids() {
            let i = id as usize;
            if self.vitals[i].phase != Consciousness::Active {
                continue;
            }
            let fighter = &self.fighters[i];
            if fighter.headbutt.diving() {
                self.poise[i].tumble = self.poise[i].tumble.max(2);
                if let Some((spin, boost)) = fighter.headbutt.dive_launch() {
                    self.pitch_in_air(id, spin, boost);
                }
                continue;
            }
            let Some((speed, cap)) = fighter.headbutt.lunge() else {
                continue;
            };
            // The lunge and the contact recoil can leave the attacker's legs
            // tilted on their heels; open the same righting window a hit opens.
            let steady = self.combat.reactions.steady_ticks;
            self.poise[i].steady = self.poise[i].steady.max(steady);
            let planted: Vec<_> = [BodyPart::LeftFoot, BodyPart::RightFoot]
                .into_iter()
                .zip(fighter.walking.state.feet)
                .filter(|(_, down)| *down)
                .map(|(part, _)| fighter.bodies[part.index()])
                .collect();
            if planted.is_empty() {
                continue;
            }
            let chest = &self.world.bodies[fighter.bodies[BodyPart::Chest.index()]];
            let facing = chest.rotation() * -Vector::z();
            let Some(forward) = vector![facing.x, 0., facing.z].try_normalize(1e-3) else {
                continue;
            };
            let trunk = [BodyPart::Head, BodyPart::Chest, BodyPart::Pelvis]
                .map(|part| fighter.bodies[part.index()]);
            let mass: f32 = trunk.iter().map(|&b| self.world.bodies[b].mass()).sum();
            let moving: f32 = trunk
                .iter()
                .map(|&b| self.world.bodies[b].mass() * self.world.bodies[b].linvel().dot(&forward))
                .sum::<f32>()
                / mass;
            let impulse = (mass * (speed - moving)).clamp(0., cap);
            if impulse == 0. {
                continue;
            }
            for &body in &trunk {
                let share = impulse * self.world.bodies[body].mass() / mass;
                self.world.bodies[body].apply_impulse(forward * share, true);
            }
            let share = impulse / planted.len() as f32;
            for foot in planted {
                self.world.bodies[foot].apply_impulse(-forward * share, true);
            }
        }
    }

    /// Whether a reaching hand's nearest opponent lies on the floor in front.
    ///
    /// Only conscious, unattached reaching hands qualify, and only a target
    /// whose pelvis is well below the reacher's, so standing fighters keep the
    /// ordinary chest-height reach.
    pub(super) fn wants_stoop(&self, id: FighterId) -> bool {
        let i = id as usize;
        let fighter = &self.fighters[i];
        if self.vitals[i].phase != Consciousness::Active
            || ![Hand::Left, Hand::Right].into_iter().any(|h| {
                fighter.hands.state(h).phase == HandPhase::Reach && !self.grips.attached(id, h)
            })
        {
            return false;
        }
        let stoop = fighter.hands.tuning.stoop;
        let hips = *self.world.bodies[fighter.bodies[BodyPart::Pelvis.index()]].translation();
        let forward = self.level_forward(id);
        self.fighter_ids().iter().any(|&other| {
            if other == id {
                return false;
            }
            let theirs = *self.world.bodies
                [self.fighters[other as usize].bodies[BodyPart::Pelvis.index()]]
            .translation();
            let flat = vector![theirs.x - hips.x, 0., theirs.z - hips.z];
            theirs.y < hips.y - stoop.trigger_drop_m
                && flat.norm() <= stoop.range_m
                && flat.dot(&forward) > 0.
        })
    }

    /// The chest's facing flattened onto the floor plane.
    fn level_forward(&self, id: FighterId) -> Vector<Real> {
        let chest = &self.world.bodies[self.fighters[id as usize].bodies[BodyPart::Chest.index()]];
        let forward = chest.rotation() * -Vector::z();
        vector![forward.x, 0., forward.z]
            .try_normalize(1e-3)
            .unwrap_or(forward)
    }

    fn shoulder(&self, id: FighterId, hand: Hand) -> Point<Real> {
        let fighter = &self.fighters[id as usize];
        let chest = &self.world.bodies[fighter.bodies[BodyPart::Chest.index()]];
        let joint = self
            .definition
            .joints
            .iter()
            .find(|j| j.child == hand.parts()[0])
            .expect("shoulder joint");
        let rest = Vector::from(self.definition.bodies[BodyPart::Chest.index()].position);
        chest.position() * Point::from(Vector::from(joint.anchor) - rest)
    }
}
