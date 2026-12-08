use super::{BodyPart, FighterId, duel_fighter::Fighter};
use crate::{
    Hand, HandPhase,
    combat::{BodyMotion, CombatTuning, HitAngle, ImpactTuning},
    physics::PhysicsWorld,
};
use rapier3d::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrikeSource {
    Punch(Hand),
    Headbutt,
    Kick,
    Dropkick,
    BellyFlop,
}

impl StrikeSource {
    pub(super) const ALL: [Self; 6] = [
        Self::Punch(Hand::Left),
        Self::Punch(Hand::Right),
        Self::Headbutt,
        Self::Kick,
        Self::Dropkick,
        Self::BellyFlop,
    ];

    fn active(self, fighter: &Fighter) -> Option<(BodyPart, u64, f32)> {
        match self {
            Self::Punch(side) => {
                let state = fighter.hands.state(side);
                (state.phase == HandPhase::Strike).then_some((
                    if fighter.aim[side as usize].is_some_and(|aim| aim.rear) {
                        side.parts()[1]
                    } else {
                        side.body()
                    },
                    state.attack_id,
                    fighter.hands.punch_strength(side),
                ))
            }
            Self::Dropkick => fighter
                .kick
                .drop_attack()
                .map(|(id, scale)| (BodyPart::Pelvis, id, scale)),
            Self::Kick => fighter.kick.strike(),
            Self::BellyFlop if fighter.headbutt.flop_heading().is_some() => fighter
                .headbutt
                .strike()
                .map(|(id, scale)| (BodyPart::Chest, id, scale)),
            Self::BellyFlop => None,
            Self::Headbutt if fighter.headbutt.flop_heading().is_some() => None,
            Self::Headbutt => fighter
                .headbutt
                .strike()
                .map(|(id, scale)| (BodyPart::Head, id, scale)),
        }
    }
    /// Base damage before region, angle and speed scaling. A headbutt commits
    /// the whole upper body and a longer recovery for about twice a punch.
    /// Returns `[base damage, reference closing speed]`.
    pub(super) fn base_damage(self, combat: &CombatTuning) -> [f32; 2] {
        let h = &combat.hits;
        match self {
            Self::Punch(_) => [h.punch_damage, h.punch_reference_speed_m_s],
            Self::Dropkick => [h.dropkick_damage, h.dropkick_reference_speed_m_s],
            Self::Kick => [h.kick_damage, h.kick_reference_speed_m_s],
            Self::Headbutt => [h.headbutt_damage, h.headbutt_reference_speed_m_s],
            Self::BellyFlop => [h.belly_flop_damage, h.headbutt_reference_speed_m_s],
        }
    }
    pub fn hand(self) -> Option<Hand> {
        match self {
            Self::Punch(side) => Some(side),
            Self::Headbutt | Self::Kick | Self::Dropkick | Self::BellyFlop => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrikeHit {
    pub tick: u64,
    pub attacker: FighterId,
    pub defender: FighterId,
    pub source: StrikeSource,
    pub attack_id: u64,
    pub region: BodyPart,
    pub closing_speed: f32,
    pub energy_j: f32,
    pub damage: f32,
    /// Horizontal unit push direction of the strike, in world space.
    pub direction: [f32; 3],
    /// Angle and speed multiplier applied to this hit, reused to scale reactions.
    pub force_scale: f32,
}

pub(super) struct ContactFrame(Vec<[BodyMotion; 15]>);

impl ContactFrame {
    pub fn capture(world: &PhysicsWorld, fighters: &[Fighter]) -> Option<Self> {
        let striking = fighters
            .iter()
            .any(|f| StrikeSource::ALL.iter().any(|s| s.active(f).is_some()));
        striking.then(|| {
            Self(
                fighters
                    .iter()
                    .map(|fighter| fighter.bodies.map(|h| BodyMotion::sample(&world.bodies[h])))
                    .collect(),
            )
        })
    }

    pub fn resolve(
        &self,
        world: &PhysicsWorld,
        fighters: &mut [Fighter],
        tuning: &ImpactTuning,
        combat: &CombatTuning,
        tick: u64,
        hits: &mut Vec<StrikeHit>,
    ) {
        for &attacker in &FighterId::ALL[..fighters.len()] {
            for (slot, source) in StrikeSource::ALL.into_iter().enumerate() {
                let fighter = &fighters[attacker as usize];
                let Some((limb, attack_id, scale)) = source.active(fighter) else {
                    continue;
                };
                let heading = self.0[attacker as usize][BodyPart::Chest.index()].forward();
                let heading = if source
                    .hand()
                    .is_some_and(|h| fighter.aim[h as usize].is_some_and(|a| a.rear))
                {
                    -heading
                } else {
                    heading
                };
                // The belly can face backwards as it rolls past horizontal. Keep the
                // launch heading for its shove; ordinary strikes follow the chest.
                let counter = fighter
                    .kick
                    .flip_strike_direction()
                    .filter(|_| source == StrikeSource::Dropkick);
                let push = fighter
                    .headbutt
                    .flop_heading()
                    .filter(|_| source == StrikeSource::BellyFlop)
                    .or(counter)
                    .unwrap_or_else(|| {
                        vector![heading.x, 0., heading.z]
                            .try_normalize(1e-4)
                            .unwrap_or(Vector::zeros())
                    });
                let mut strongest: [Option<StrikeHit>; FighterId::ALL.len()] =
                    [None; FighterId::ALL.len()];
                // Several striking colliders can land together. Count one hit per opponent.
                let limbs: &[BodyPart] = match source {
                    StrikeSource::Dropkick if counter.is_some() => &[
                        BodyPart::LeftFoot,
                        BodyPart::RightFoot,
                        BodyPart::LeftShin,
                        BodyPart::RightShin,
                    ],
                    StrikeSource::Dropkick => &[
                        BodyPart::LeftFoot,
                        BodyPart::RightFoot,
                        BodyPart::LeftShin,
                        BodyPart::RightShin,
                        BodyPart::Pelvis,
                    ],
                    StrikeSource::BellyFlop => &[BodyPart::Chest, BodyPart::Pelvis],
                    _ => std::slice::from_ref(&limb),
                };
                for part in limbs {
                    let collider = world.bodies[fighter.bodies[part.index()]].colliders()[0];
                    let striker = self.0[attacker as usize][part.index()];
                    for pair in world
                        .narrow_phase
                        .contact_pairs_with(collider)
                        .filter(|p| p.has_any_active_contact)
                    {
                        let first = pair.collider1 == collider;
                        let other = if first {
                            pair.collider2
                        } else {
                            pair.collider1
                        };
                        let Some(body) = world.colliders[other].parent() else {
                            continue;
                        };
                        let Some((defender, region)) =
                            Fighter::other_limb(fighters, attacker, body)
                        else {
                            continue;
                        };
                        if fighter.last_hit[slot][defender as usize] == attack_id {
                            continue;
                        }
                        let index = region.index();
                        let struck = self.0[defender as usize][index];
                        let Some(speed) =
                            closing_speed(pair, first, counter.unwrap_or(heading), striker, struck)
                        else {
                            continue;
                        };
                        let facing = self.0[defender as usize][BodyPart::Chest.index()].forward();
                        let angle = HitAngle::classify(facing, push);
                        let [base, reference] = source.base_damage(combat);
                        let Some((energy_j, damage)) = tuning.evaluate(
                            speed,
                            [striker.mass, struck.mass],
                            region,
                            [base * scale, reference],
                            angle,
                            &combat.hits,
                        ) else {
                            continue;
                        };
                        let force_scale = angle.multiplier(&combat.hits)
                            * combat.hits.speed_scale(speed, reference);
                        let best = &mut strongest[defender as usize];
                        if best.is_none_or(|hit| {
                            damage > hit.damage
                                || (damage == hit.damage && index < hit.region.index())
                        }) {
                            *best = Some(StrikeHit {
                                tick,
                                attacker,
                                defender,
                                source,
                                attack_id,
                                region,
                                closing_speed: speed,
                                energy_j,
                                damage,
                                direction: push.into(),
                                force_scale,
                            });
                        }
                    }
                }
                for hit in strongest.into_iter().flatten() {
                    fighters[attacker as usize].last_hit[slot][hit.defender as usize] = attack_id;
                    hits.push(hit);
                }
            }
        }
    }
}

fn closing_speed(
    pair: &ContactPair,
    attacker_first: bool,
    heading: Vector<Real>,
    attacker: BodyMotion,
    target: BodyMotion,
) -> Option<Real> {
    let mut fastest: Option<Real> = None;
    for manifold in &pair.manifolds {
        let normal = if attacker_first {
            manifold.data.normal
        } else {
            -manifold.data.normal
        };
        if heading.dot(&normal) <= 0.0 {
            continue;
        }
        for point in manifold.points.iter().filter(|p| p.data.impulse > 0.0) {
            // Each limb collider shares its body's local frame. Reconstruct both
            // point velocities before solve so the collision has not removed closing speed.
            let (a, b) = if attacker_first {
                (point.local_p1, point.local_p2)
            } else {
                (point.local_p2, point.local_p1)
            };
            let speed = (attacker.point_velocity(a) - target.point_velocity(b)).dot(&normal);
            fastest = Some(fastest.map_or(speed, |old| old.max(speed)));
        }
    }
    fastest
}
