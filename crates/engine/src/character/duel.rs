use super::{
    CharacterDefinition, CharacterError, RagdollBodyState,
    duel_fighter::{Control, Fighter},
    fighter_control::MotorPresets,
    rig_frame::{RigFrame, body_states},
};
use crate::{Hand, HandState, PhysicsConfig, physics::PhysicsWorld};
use rapier3d::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FighterId {
    First,
    Second,
    Third,
    Fourth,
    Fifth,
    Sixth,
    Seventh,
    Eighth,
}

impl FighterId {
    pub const ALL: [Self; 8] = [
        Self::First,
        Self::Second,
        Self::Third,
        Self::Fourth,
        Self::Fifth,
        Self::Sixth,
        Self::Seventh,
        Self::Eighth,
    ];

    /// The other member of an adjacent sparring pair in fixture code.
    pub fn opponent(self) -> Self {
        Self::ALL[self as usize ^ 1]
    }
}

pub struct Duel {
    world: PhysicsWorld,
    arena: Option<crate::arena::Skyline>,
    melee: Option<crate::MeleeState>,
    fighters: Vec<Fighter>,
    definition: CharacterDefinition,
    presets: MotorPresets,
    impact: crate::combat::ImpactTuning,
    lifting: Vec<bool>,
    throws: [throws::ThrowState; 8],
    pulls: Vec<mantle::Pull>,
    springs: [mantle::LedgeSpring; 8],
    vitals: Vec<crate::Vitals>,
    health_rules: crate::combat::HealthRules,
    changes: Vec<(FighterId, crate::Consciousness)>,
    grips: super::duel_grips::Grips,
    hits: Vec<super::StrikeHit>,
    footsteps: [landings::Footsteps; 8],
    landings: [Option<(u64, u8)>; 8],
    physics: PhysicsConfig,
    tick: u64,
    tour_seed: Option<u32>,
    swimmers: [water::Swimmer; 8],
    combat: crate::combat::CombatTuning,
    poise: Vec<poise::Poise>,
}

impl Duel {
    pub fn new(physics: PhysicsConfig) -> Result<Self, CharacterError> {
        Self::create(physics, false, 2)
    }
    pub fn skyline(physics: PhysicsConfig) -> Result<Self, CharacterError> {
        Self::create(physics, true, 2)
    }
    pub fn fighter_ids(&self) -> &'static [FighterId] {
        &FighterId::ALL[..self.fighters.len()]
    }
    fn create(physics: PhysicsConfig, skyline: bool, count: usize) -> Result<Self, CharacterError> {
        let map = skyline.then(crate::MapDefinition::skyline).transpose()?;
        Self::on_map(physics, count, map, None)
    }
    fn on_map(
        physics: PhysicsConfig,
        count: usize,
        map: Option<crate::MapDefinition>,
        tour_seed: Option<u32>,
    ) -> Result<Self, CharacterError> {
        if !(2..=FighterId::ALL.len()).contains(&count) {
            return Err(CharacterError::Invalid("Skyline requires 2 to 8 fighters"));
        }
        physics.validate()?;
        let definition = CharacterDefinition::bundled()?;
        let mut world = PhysicsWorld::new(&physics);
        let arena = if let Some(map) = map {
            Some(crate::arena::Skyline::from_map(&mut world, map)?)
        } else {
            world
                .colliders
                .insert(ColliderBuilder::cuboid(6., 0.5, 6.).translation(vector![0., -0.5, 0.]));
            None
        };
        let spawn = |index: usize| {
            if let Some(a) = &arena {
                let slot = a.definition.spawns[index];
                (
                    slot.position,
                    Rotation::from_axis_angle(&Vector::y_axis(), slot.yaw),
                )
            } else if index == 0 {
                ([0.15, 0., 0.28], Rotation::identity())
            } else {
                (
                    [-0.15, 0., -0.28],
                    Rotation::from_quaternion(nalgebra::Quaternion::new(0., 0., 1., 0.)),
                )
            }
        };
        let combat = crate::combat::CombatTuning::bundled()?;
        let mut fighters = Vec::with_capacity(count);
        for index in 0..count {
            let (at, heading) = spawn(index);
            let fighter = Fighter::spawn(&mut world, &definition, at, heading)?;
            fighters.push(fighter);
        }
        let health_rules = crate::combat::HealthRules::bundled()?;
        Ok(Self {
            world,
            arena,
            melee: None,
            fighters,
            definition,
            presets: MotorPresets::bundled()?,
            impact: crate::combat::ImpactTuning::bundled()?,
            lifting: vec![false; count],
            throws: Default::default(),
            pulls: vec![Default::default(); count],
            springs: Default::default(),
            vitals: vec![crate::Vitals::new(&health_rules); count],
            health_rules,
            changes: Vec::with_capacity(count),
            footsteps: Default::default(),
            landings: [None; 8],
            hits: Vec::with_capacity(2 * count),
            grips: super::duel_grips::Grips::new(count)?,
            physics,
            tick: 0,
            tour_seed,
            swimmers: Default::default(),
            combat,
            poise: vec![Default::default(); count],
        })
    }
    pub fn hits(&self) -> &[super::StrikeHit] {
        &self.hits
    }
    pub fn definition(&self) -> &CharacterDefinition {
        &self.definition
    }
    pub fn tick(&self) -> u64 {
        self.tick
    }
    pub fn step(&mut self) {
        self.step_with_forfeits(0);
    }
    pub fn step_with_forfeits(&mut self, forfeits: u8) {
        self.changes.clear();
        let playing = self.playing_tick();
        if forfeits != 0 {
            for &id in self.fighter_ids() {
                if forfeits & (1 << id as u8) != 0 {
                    self.eliminate(id);
                }
            }
        }
        if !playing {
            self.hits.clear();
            if let Some(a) = &mut self.arena {
                a.events.clear();
            }
            return;
        }
        // Every fighter publishes commands before the shared solve so gravity and contact age advance once.
        for &id in self.fighter_ids() {
            for hand in [Hand::Left, Hand::Right] {
                if self.fighters[id as usize].hands.pending(hand) {
                    let aim = super::punch_aim::select(
                        &self.world,
                        &self.definition,
                        &self.fighters,
                        &self.vitals,
                        id,
                        hand,
                    );
                    let fighter = &mut self.fighters[id as usize];
                    fighter.aim[hand as usize] = aim;
                    fighter.hands.set_targeted(hand, aim.is_some());
                }
            }
            self.update_tiger_stance(id);
            self.apply_limp_damping(id);
            let stoop = self.wants_stoop(id);
            self.fighters[id as usize].hands.stoop = stoop;
            let vitals = self.vitals(id);
            let control = match vitals.phase {
                crate::Consciousness::Eliminated => continue,
                crate::Consciousness::Active => {
                    self.spring_from_ledge(id);
                    let pulling = self.pull_from_ledge(id);
                    let attached = [Hand::Left, Hand::Right].map(|h| self.grips.attached(id, h));
                    let posture =
                        self.requested_ground_posture(id, pulling || attached.contains(&true));
                    Control::Active {
                        posture,
                        pulling,
                        braced_feet: self.pulls[id as usize].braced_feet,
                        lifting: self.lifting[id as usize] && !pulling,
                        attached,
                        stamina: self.grips.stamina_mut(id),
                        arena: self.arena.as_ref(),
                    }
                }
                crate::Consciousness::KnockedOut => Control::Incapacitated {
                    effort: 0.,
                    crumple: !self.held_by_other(id),
                },
                crate::Consciousness::Recovering => Control::Incapacitated {
                    effort: vitals.waking_effort(self.tick + 1, &self.health_rules),
                    crumple: true,
                },
            };
            self.fighters[id as usize].prepare(
                &mut self.world,
                &self.definition,
                &self.physics,
                self.tick,
                &self.presets,
                control,
            );
        }
        self.drive_throws();
        self.drive_dropkicks();
        let contacts = super::duel_contacts::ContactFrame::capture(&self.world, &self.fighters);
        if let Some(a) = &mut self.arena {
            a.step(&mut self.world, self.tick + 1);
            self.grips.release_disabled(&mut self.world);
        }
        let mut approach = [0.; 8];
        for (slot, fighter) in self.fighters.iter().enumerate() {
            approach[slot] = self.world.bodies[fighter.bodies[crate::BodyPart::Pelvis.index()]]
                .linvel()
                .y;
        }
        self.apply_water();
        self.drive_punches();
        self.drive_headbutts();
        let vitals = &self.vitals;
        self.grips
            .assist_reach(&mut self.world, &self.fighters, |id| {
                vitals[id as usize].phase == crate::Consciousness::Active
            });
        self.apply_poise();
        self.sample_thrown_motion();
        let props = prop_impacts::PropImpacts::capture(self);
        self.world.step();
        self.tick += 1;
        self.record_landings(&approach);
        self.record_footsteps();
        self.hits.clear();
        self.grips.acquire(
            &mut self.world,
            &self.fighters,
            self.arena.as_ref(),
            self.tick,
            |id| self.pulls[id as usize].held,
        );
        self.grips.settle(
            &mut self.world,
            self.physics.solver_iterations,
            |id, world| {
                let slot = id as usize;
                if self.vitals[slot].phase != crate::Consciousness::Active {
                    return None;
                }
                let fighter = &self.fighters[slot];
                let hip = &world.bodies[fighter.bodies[crate::BodyPart::Pelvis.index()]];
                fighter.walking.supported_walk_fraction(*hip.linvel())
            },
        );
        if let Some(frame) = contacts {
            frame.resolve(
                &self.world,
                &mut self.fighters,
                &self.impact,
                &self.combat,
                self.tick,
                &mut self.hits,
            );
        }
        let mut impact_damage = [0.; 8];
        self.resolve_slam_impacts(&mut impact_damage);
        if let Some(frame) = props {
            frame.resolve(self, &mut impact_damage);
        }
        self.scale_incoming_impacts(&mut impact_damage);
        let mut damage = self.settle_aerial_strikes();
        for (total, impact) in damage.iter_mut().zip(impact_damage) {
            *total += impact;
        }
        self.resolve_health(damage);
        self.react_to_hits();
        self.knockdown_outcomes();
        self.score_round();
    }
    pub fn hand_state(&self, who: FighterId, hand: Hand) -> HandState {
        let mut state = self.fighters[who as usize].hands.state(hand);
        if self.grips.attached(who, hand) {
            state.phase = crate::HandPhase::Gripping;
        }
        state
    }
    pub fn stamina(&self, who: FighterId) -> f32 {
        self.grips.stamina(who)
    }
    pub fn arena_grip(&self, who: FighterId, hand: Hand) -> Option<u16> {
        self.grips.arena_target(who, hand)
    }
    pub fn grip(&self, who: FighterId, hand: Hand) -> Option<super::GripState> {
        self.grips.state(who, hand)
    }
    pub fn body_states(&self, who: FighterId) -> Vec<RagdollBodyState> {
        body_states(RigFrame {
            world: &self.world,
            parts: self.fighters[who as usize].parts(&self.definition, &self.physics, self.tick),
        })
    }
    pub fn hand_contact_impulse(&self, who: FighterId, hand: Hand) -> f32 {
        let fist = self.fighters[who as usize].hand_collider(&self.world, hand);
        self.world
            .narrow_phase
            .contact_pairs_with(fist)
            .filter(|pair| {
                let other = if pair.collider1 == fist {
                    pair.collider2
                } else {
                    pair.collider1
                };
                pair.has_any_active_contact
                    && self.world.colliders[other]
                        .parent()
                        .and_then(|body| Fighter::other_limb(&self.fighters, who, body))
                        .is_some()
            })
            .map(|pair| pair.total_impulse_magnitude())
            .sum()
    }
    pub fn reset(&mut self) {
        if let Some(seed) = self.tour_seed {
            let m = self.melee.as_ref().expect("tour has scoring");
            *self = Self::tour_match(
                self.physics.clone(),
                self.fighters.len(),
                (u64::from(seed) << 32) | 1,
                m.wins(),
            )
            .expect("validated tour");
            return;
        }
        let melee = self
            .melee
            .as_ref()
            .map(|m| crate::MeleeState::new(self.fighters.len(), m.round_id + 1));
        *self = Self::create(
            self.physics.clone(),
            self.arena.is_some(),
            self.fighters.len(),
        )
        .expect("validated duel configuration");
        self.melee = melee;
    }
}

#[cfg(test)]
#[path = "duel_lift_tests.rs"]
mod lift_tests;

#[path = "duel_landings.rs"]
mod landings;

#[path = "duel_water.rs"]
mod water;

#[path = "duel_health.rs"]
mod health;

#[path = "duel_poise.rs"]
mod poise;

#[path = "duel_prop_impacts.rs"]
mod prop_impacts;
#[path = "duel_reactions.rs"]
mod reactions;
#[path = "duel_strikes.rs"]
mod strikes;
#[path = "duel_throws.rs"]
mod throws;

#[path = "duel_input.rs"]
mod input;

#[path = "duel_arena.rs"]
mod map;

#[path = "duel_match.rs"]
mod rounds;

#[cfg(test)]
#[path = "ledge_tests.rs"]
mod ledge_tests;

#[cfg(test)]
#[path = "mantle_tests.rs"]
mod mantle_tests;

#[path = "duel_dropkick.rs"]
mod dropkick;

#[path = "duel_mantle.rs"]
mod mantle;

#[cfg(test)]
#[path = "mantle_constraints.rs"]
mod mantle_constraints;

#[cfg(test)]
#[path = "skyline_roster_tests.rs"]
mod roster_tests;

#[cfg(test)]
#[path = "headbutt_tests.rs"]
mod headbutt_tests;

#[cfg(test)]
#[path = "punch_aim_tests.rs"]
mod punch_aim_tests;

#[cfg(test)]
#[path = "match_rig_tests.rs"]
mod match_rig_tests;

#[cfg(test)]
#[path = "grip_loop_tests.rs"]
mod grip_loop_tests;

#[cfg(test)]
#[path = "prop_stress/mod.rs"]
mod prop_stress;

#[cfg(test)]
#[path = "punch_drive_tests.rs"]
mod punch_drive_tests;

#[cfg(test)]
#[path = "knockdown_tests.rs"]
mod knockdown_tests;

#[cfg(test)]
#[path = "throw_tests.rs"]
mod throw_tests;

#[cfg(test)]
#[path = "tone_tests.rs"]
mod tone_tests;

#[cfg(test)]
#[path = "kick_tests.rs"]
mod kick_tests;

#[cfg(test)]
#[path = "ground_posture_tests.rs"]
mod ground_posture_tests;
