//! Shared Jelly Melee controller for keyboard and hosted matches.

mod damage;
mod grips;
mod hands;
mod matchplay;
mod moves;
mod pickup;
mod throw;
mod tuning;
mod water;

#[cfg(test)]
mod contact_tests;
#[cfg(test)]
mod grip_tests;
#[cfg(test)]
mod tests;

use crate::beast::{ArmCommand, Beast, BeastInput, BeastTuning, Stance, rig};
use crate::combat::{HealthRules, WakeButton};
use crate::physics::PhysicsWorld;
use crate::{
    BodyPart, CharacterError, Consciousness, FixtureState, Hand, HandPhase, HandState, MeleeState,
    PhysicsConfig, RagdollBodyState, Vitals,
};
use hands::HandAction;
use rapier3d::prelude::*;
use std::collections::HashMap;
pub use tuning::BrawlTuning;

pub use crate::{FighterId, GripState, StrikeHit, StrikeSource};

pub(crate) struct Fighter {
    pub beast: Beast,
    pub vitals: Vitals,
    pub hands: [HandAction; 2],
    direction: [f32; 2],
    run: bool,
    jump: bool,
    jump_pressed: bool,
    pull: grips::Pull,
    kick: bool,
    headbutt: bool,
    lift: bool,
    carry: throw::Carry,
    /// Last strike id that damaged each opponent, so one punch is one hit record.
    last_hit: [[u64; 8]; 3],
    active_move: Option<moves::Move>,
    footstep: Option<u64>,
    landing: Option<(u64, u8)>,
    stride: f32,
    fall_speed: f32,
    eliminated: bool,
    swimmer: water::Swimmer,
}

pub struct Duel {
    world: PhysicsWorld,
    arena: Option<crate::arena::Skyline>,
    melee: Option<MeleeState>,
    tour_seed: Option<u32>,
    physics: PhysicsConfig,
    tuning: BeastTuning,
    brawl: BrawlTuning,
    lift_tuning: crate::combat::HandTuning,
    health_rules: HealthRules,
    definition: crate::CharacterDefinition,
    fighters: Vec<Fighter>,
    grips: crate::character::Grips,
    /// Collider → (fighter slot, part), for attributing contact impulses.
    owners: HashMap<ColliderHandle, (usize, BodyPart)>,
    tick: u64,
    next_attack: u64,
    hits: Vec<StrikeHit>,
    changes: Vec<(FighterId, Consciousness)>,
}

impl Duel {
    /// Two beasts on a flat test floor, for fixtures and practice.
    pub fn new(physics: PhysicsConfig) -> Result<Self, CharacterError> {
        Self::on_map(physics, 2, None, None)
    }

    pub fn skyline(physics: PhysicsConfig) -> Result<Self, CharacterError> {
        Self::on_map(physics, 2, Some(crate::MapDefinition::skyline()?), None)
    }

    pub(crate) fn on_map(
        physics: PhysicsConfig,
        count: usize,
        map: Option<crate::MapDefinition>,
        tour_seed: Option<u32>,
    ) -> Result<Self, CharacterError> {
        if !(2..=FighterId::ALL.len()).contains(&count) {
            return Err(CharacterError::Invalid("a melee needs 2 to 8 fighters"));
        }
        physics.validate()?;
        let tuning = BeastTuning::bundled()?;
        let brawl = BrawlTuning::bundled()?;
        let mut world = PhysicsWorld::new(&physics);
        let arena = match map {
            Some(map) => Some(crate::arena::Skyline::from_map(&mut world, map)?),
            None => {
                world.colliders.insert(
                    ColliderBuilder::cuboid(6., 0.5, 6.)
                        .translation(vector![0., -0.5, 0.])
                        .collision_groups(crate::arena::stage_groups()),
                );
                None
            }
        };
        let health_rules = HealthRules::bundled()?;
        let mut owners = HashMap::new();
        let mut fighters = Vec::with_capacity(count);
        for slot in 0..count {
            let (at, yaw) = match &arena {
                Some(a) => {
                    let s = a.definition.spawns[slot];
                    (s.position, s.yaw)
                }
                // Facing pair 0.7 m apart: the practice distance for strikes.
                None if slot == 0 => ([0.0, 0.0, 0.35], 0.0),
                None => ([0.0, 0.0, -0.35], std::f32::consts::PI),
            };
            let beast = Beast::spawn(&mut world, slot, at, yaw, &tuning);
            for (i, &c) in beast.body.colliders.iter().enumerate() {
                owners.insert(c, (slot, BodyPart::ALL[i]));
            }
            fighters.push(Fighter {
                beast,
                vitals: Vitals::new(&health_rules),
                hands: Default::default(),
                direction: [0.0; 2],
                run: false,
                jump: false,
                jump_pressed: false,
                pull: Default::default(),
                kick: false,
                headbutt: false,
                lift: false,
                carry: Default::default(),
                last_hit: [[0; 8]; 3],
                active_move: None,
                footstep: None,
                landing: None,
                stride: 0.0,
                fall_speed: 0.0,
                eliminated: false,
                swimmer: Default::default(),
            });
        }
        Ok(Self {
            world,
            arena,
            melee: None,
            tour_seed,
            physics,
            tuning,
            brawl,
            lift_tuning: crate::combat::HandTuning::bundled()?,
            health_rules,
            definition: rig::definition(),
            fighters,
            grips: crate::character::Grips::new(count)?,
            owners,
            tick: 0,
            next_attack: 1,
            hits: Vec::with_capacity(2 * count),
            changes: Vec::with_capacity(count),
        })
    }

    pub fn fighter_ids(&self) -> &'static [FighterId] {
        &FighterId::ALL[..self.fighters.len()]
    }
    pub fn hits(&self) -> &[StrikeHit] {
        &self.hits
    }
    pub fn definition(&self) -> &crate::CharacterDefinition {
        &self.definition
    }
    pub fn tick(&self) -> u64 {
        self.tick
    }
    pub fn vitals(&self, id: FighterId) -> Vitals {
        self.fighters[id as usize].vitals
    }
    pub fn consciousness_changes(&self) -> &[(FighterId, Consciousness)] {
        &self.changes
    }
    pub fn stance(&self, id: FighterId) -> Stance {
        self.fighters[id as usize].beast.stance
    }
    pub fn hand_state(&self, who: FighterId, hand: Hand) -> HandState {
        let mut state = self.fighters[who as usize].hands[hand as usize].state();
        if self.grips.attached(who, hand) {
            state.phase = HandPhase::Gripping;
        }
        state
    }
    pub fn stamina(&self, who: FighterId) -> f32 {
        self.grips.stamina(who)
    }
    pub fn grip(&self, who: FighterId, hand: Hand) -> Option<GripState> {
        self.grips.state(who, hand)
    }
    pub fn arena_grip(&self, who: FighterId, hand: Hand) -> Option<u16> {
        self.grips.arena_target(who, hand)
    }
    pub fn breath_remaining(&self, id: FighterId) -> u16 {
        self.fighters[id as usize].swimmer.breath()
    }
    pub fn arena_events(&self) -> &[crate::SkylineEvent] {
        self.arena.as_ref().map_or(&[], |a| &a.events)
    }
    pub fn rig_definition() -> crate::CharacterDefinition {
        rig::definition()
    }
    pub fn last_footstep(&self, id: FighterId) -> Option<u64> {
        self.fighters[id as usize].footstep
    }
    pub fn last_landing(&self, id: FighterId) -> Option<(u64, u8)> {
        self.fighters[id as usize].landing
    }
    pub fn map_definition(&self) -> Option<&crate::MapDefinition> {
        self.arena.as_ref().map(|a| &a.definition)
    }
    pub fn arena_states(&self) -> Vec<crate::ArenaBodyState> {
        self.arena
            .as_ref()
            .map(|a| a.states(&self.world))
            .unwrap_or_default()
    }

    pub fn body_states(&self, who: FighterId) -> Vec<RagdollBodyState> {
        let beast = &self.fighters[who as usize].beast;
        BodyPart::ALL
            .iter()
            .map(|&part| {
                let rb = &self.world.bodies[beast.part(part)];
                let p = rb.translation();
                let q = rb.rotation();
                let v = rb.linvel();
                let w = rb.angvel();
                RagdollBodyState {
                    part,
                    state: FixtureState {
                        position: [p.x, p.y, p.z],
                        rotation: [q.i, q.j, q.k, q.w],
                        linear_velocity: [v.x, v.y, v.z],
                        angular_velocity: [w.x, w.y, w.z],
                        mass: rb.mass(),
                    },
                }
            })
            .collect()
    }

    pub fn reset(&mut self) {
        let map = self.arena.as_ref().map(|a| a.definition.clone());
        let melee = self.melee.clone();
        let mut fresh = Self::on_map(
            self.physics.clone(),
            self.fighters.len(),
            map,
            self.tour_seed,
        )
        .expect("a running game's configuration stays valid");
        fresh.melee = melee;
        *self = fresh;
    }

    fn accepts_input(&self, id: FighterId) -> bool {
        self.fighters[id as usize].vitals.phase == Consciousness::Active
            && self
                .melee
                .as_ref()
                .is_none_or(|m| m.phase == crate::MeleePhase::Playing)
    }

    // --- Input -------------------------------------------------------------

    pub fn set_input(
        &mut self,
        who: FighterId,
        direction: [f32; 2],
        run: bool,
    ) -> Result<(), CharacterError> {
        if !direction.iter().all(|v| v.is_finite()) {
            return Err(CharacterError::Invalid("movement must be finite"));
        }
        let f = &mut self.fighters[who as usize];
        f.direction = direction;
        f.run = run;
        Ok(())
    }
    pub fn set_jump(&mut self, who: FighterId, held: bool) {
        // Gang Beasts' loading-screen hint and forum regulars: mash jump to
        // wake (melee reference §3); each fresh press shortens the knockout.
        self.fighters[who as usize]
            .vitals
            .wake_input(WakeButton::Jump, held);
        // Keyboard down and up may arrive between fixed steps. Keep the edge
        // until one live step consumes it, even if the key is already up.
        let active = self.accepts_input(who);
        let f = &mut self.fighters[who as usize];
        f.jump_pressed |= active && held && !f.jump;
        f.jump = held;
    }
    pub fn clear_jump(&mut self, who: FighterId) {
        self.fighters[who as usize]
            .vitals
            .cancel_wake_input(WakeButton::Jump);
        self.fighters[who as usize].jump = false;
        self.fighters[who as usize].jump_pressed = false;
    }
    pub fn set_kick(&mut self, who: FighterId, held: bool) {
        if held && !self.fighters[who as usize].kick {
            let fighter = &self.fighters[who as usize];
            let jumping = fighter.jump_pressed || fighter.beast.stance == Stance::Airborne;
            self.begin_move(
                who,
                if jumping {
                    StrikeSource::Dropkick
                } else {
                    StrikeSource::Kick
                },
            );
        }
        self.fighters[who as usize].kick = held;
    }
    pub fn clear_kick(&mut self, who: FighterId) {
        let f = &mut self.fighters[who as usize];
        f.kick = false;
        if f.active_move
            .is_some_and(|m| matches!(m.source, StrikeSource::Kick | StrikeSource::Dropkick))
        {
            f.active_move = None;
        }
    }
    pub fn set_headbutt(&mut self, who: FighterId, held: bool) {
        if held && !self.fighters[who as usize].headbutt {
            self.begin_move(who, StrikeSource::Headbutt);
        }
        self.fighters[who as usize].headbutt = held;
    }
    pub fn clear_headbutt(&mut self, who: FighterId) {
        let f = &mut self.fighters[who as usize];
        f.headbutt = false;
        if f.active_move
            .is_some_and(|m| m.source == StrikeSource::Headbutt)
        {
            f.active_move = None;
        }
    }
    pub fn set_lift(&mut self, who: FighterId, held: bool) {
        if !held && self.fighters[who as usize].lift {
            if let Some(g) = self
                .grip(who, Hand::Left)
                .or_else(|| self.grip(who, Hand::Right))
            {
                self.throw_if_ready(who, g.target);
            }
        }
        self.fighters[who as usize].lift = held;
    }
    pub fn set_hand(&mut self, who: FighterId, hand: Hand, held: bool) {
        let active = self.accepts_input(who);
        let tick = self.tick;
        let id = self.next_attack;
        let f = &mut self.fighters[who as usize];
        let action = &mut f.hands[hand as usize];
        if held && active && f.active_move.is_none() {
            action.press(tick, id, &self.brawl.hands);
            if action.attack_id == id {
                self.next_attack += 1;
            }
        } else if held && active && !action.held {
            // Hosted inputs deliver edges only. Remember a hold begun during
            // recovery, but never queue a delayed punch if the player lets go.
            action.held = true;
            action.attack_id = id;
            self.next_attack += 1;
        } else if !held {
            action.release();
            let grip = self.grip(who, hand);
            self.grips.release(&mut self.world, who, hand);
            if let Some(g) = grip {
                let other = if hand == Hand::Left {
                    Hand::Right
                } else {
                    Hand::Left
                };
                if self
                    .grip(who, other)
                    .is_none_or(|held| held.target != g.target)
                {
                    self.throw_if_ready(who, g.target);
                }
            }
        }
    }
    pub fn clear_hands(&mut self, who: FighterId) {
        self.fighters[who as usize].carry = Default::default();
        self.drop_grips(who);
        for action in &mut self.fighters[who as usize].hands {
            action.clear();
        }
    }
    pub fn kick_held(&self, who: FighterId) -> bool {
        self.fighters[who as usize].kick
    }
    pub fn headbutt_held(&self, who: FighterId) -> bool {
        self.fighters[who as usize].headbutt
    }
    pub fn lift_held(&self, who: FighterId) -> bool {
        self.fighters[who as usize].lift
    }

    // --- Simulation --------------------------------------------------------

    pub fn step(&mut self) {
        self.step_with_forfeits(0);
    }

    pub fn step_with_forfeits(&mut self, forfeits: u8) {
        self.changes.clear();
        for slot in 0..self.fighters.len() {
            if forfeits & (1 << slot) != 0 {
                self.eliminate(slot);
            }
        }
        if !self.playing_tick() {
            self.hits.clear();
            if let Some(a) = &mut self.arena {
                a.events.clear();
            }
            return;
        }
        for slot in 0..self.fighters.len() {
            self.drive(slot);
        }
        if let Some(a) = &mut self.arena {
            a.step(&mut self.world, self.tick + 1);
        }
        let falling: Vec<f32> = self
            .fighters
            .iter()
            .map(|f| self.world.bodies[f.beast.part(BodyPart::Pelvis)].linvel().y)
            .collect();
        self.grips.release_disabled(&mut self.world);
        self.grips
            .assist_reach(&mut self.world, &self.fighters, |id| {
                self.fighters[id as usize].vitals.phase == Consciousness::Active
            });
        self.apply_water();
        self.assist_lifts();
        self.pull_up();
        let motion = self.capture_motion();
        self.world.step();
        self.tick += 1;
        self.hits.clear();
        self.settle_grips();
        let damage = self.resolve_damage(&motion);
        // Hit detection must see the same phase that drove the hand this tick.
        for fighter in &mut self.fighters {
            fighter.advance_move();
            for action in &mut fighter.hands {
                action.advance(&self.brawl.hands);
            }
        }
        self.advance_vitals(damage);
        self.record_steps(&falling);
        self.score_round();
    }

    /// Publish one fighter's muscles for this tick.
    fn drive(&mut self, slot: usize) {
        let active = self.fighters[slot].vitals.phase == Consciousness::Active
            && !self.fighters[slot].eliminated;
        if !active {
            let f = &mut self.fighters[slot];
            f.beast.stoop = false;
            f.beast.pitch = 0.;
            f.beast.set_input(BeastInput::default());
            if !f.eliminated {
                f.beast
                    .control(&mut self.world, &self.tuning, crate::TICK_SECONDS);
            }
            return;
        }
        let playing = self
            .melee
            .as_ref()
            .is_none_or(|m| m.phase == crate::MeleePhase::Playing);
        for hand in [Hand::Left, Hand::Right] {
            if self.fighters[slot].hands[hand as usize].just_started {
                let target = self.punch_target(slot);
                self.fighters[slot].hands[hand as usize].target = target;
                if let Some(t) = target {
                    let from = self.fighters[slot]
                        .beast
                        .position(&self.world, BodyPart::Chest);
                    self.fighters[slot].beast.face_towards(t - from);
                }
            }
        }
        if self.fighters[slot]
            .active_move
            .is_some_and(|m| m.age == 0 && m.source == StrikeSource::Headbutt)
        {
            if let Some(target) = self.punch_target(slot) {
                let f = &mut self.fighters[slot].beast;
                f.face_towards(target - f.position(&self.world, BodyPart::Chest));
            }
        }
        let low = self.floor_targets(slot);
        self.fighters[slot].beast.stoop = low.iter().any(Option::is_some);
        let (high, approach) = if self.fighters[slot].beast.stoop {
            ([None; 2], Vector::zeros())
        } else {
            self.standing_reach(slot)
        };
        self.prepare_throw(slot);
        let commands = [Hand::Left, Hand::Right]
            .map(|h| self.arm_command(slot, h, low[h as usize].or(high[h as usize])));
        let holding = [Hand::Left, Hand::Right]
            .iter()
            .any(|&hand| self.grip(FighterId::ALL[slot], hand).is_some());
        let f = &mut self.fighters[slot];
        f.beast.tone = if holding && f.lift && !f.beast.stoop {
            1.12
        } else {
            1.0
        };
        f.beast.arms = commands;
        f.beast.pitch = f
            .active_move
            .map_or(-0.24 * f.carry.windup(), moves::Move::pitch);
        let mut direction = f.direction;
        // A planted reach gets one short approach, never an endless walk
        // toward an unreachable target. A new movement input takes precedence.
        if f.beast.stoop && direction == [0., 0.] && f.hands.iter().any(|a| a.approaching()) {
            let forward = f.beast.forward();
            let hip = f.beast.position(&self.world, BodyPart::Pelvis);
            let offset = low[0].map_or(forward, |p| p - hip);
            let aim = vector![offset.x, 0., offset.z]
                .try_normalize(0.01)
                .unwrap_or(forward);
            let step = if !holding && aim.dot(&forward) < 0.85 {
                aim
            } else {
                forward
            };
            direction = [step.x * 0.55, step.z * 0.55];
        }
        if direction == [0., 0.] && approach.norm() > 0.2 {
            direction = [approach.x, approach.z];
        }
        // Count assistance only near a candidate. Holding a hand while
        // running across the stage must not spend its reach before arrival.
        if f.beast.stoop || approach.norm() > 0.2 {
            for hand in &mut f.hands {
                hand.guide();
            }
        }
        let input = if playing {
            BeastInput {
                direction,
                run: f.run,
                jump: std::mem::take(&mut f.jump_pressed) || f.jump,
            }
        } else {
            BeastInput::default()
        };
        f.beast.set_input(input);
        f.beast
            .control(&mut self.world, &self.tuning, crate::TICK_SECONDS);
        f.drive_move(&mut self.world);
        for hand in [Hand::Left, Hand::Right] {
            let action = &f.hands[hand as usize];
            if !action.striking() {
                continue;
            }
            let fist = f.beast.part(hand.body());
            let chest = f.beast.part(BodyPart::Chest);
            let h = &self.brawl.hands;
            // A planted punch transfers weight once. The arm drive alone cannot
            // move the whole fighter, and there is no floor to push off in midair.
            if action.starts_strike() && f.beast.grounded {
                for &part in f.beast.body.parts.iter().chain([&f.beast.body.ball]) {
                    let rb = &mut self.world.bodies[part];
                    rb.apply_impulse(
                        f.beast.forward() * h.plant_speed_m_s * action.power * rb.mass(),
                        true,
                    );
                }
            }
            let from = *self.world.bodies[fist].center_of_mass();
            let dir = action
                .target
                .and_then(|to| (to - from).try_normalize(1e-4))
                .unwrap_or(f.beast.forward());
            let push = dir * h.fist_impulse_n_s * action.power;
            self.world.bodies[fist].apply_impulse(push, true);
            self.world.bodies[chest].apply_impulse(-push, true);
        }
    }

    /// Head of the nearest conscious-or-not opponent in front, preferred by
    /// Gang Beasts' punch targeting (IndieDB "Head Targeting", patch 1.0.5).
    fn punch_target(&self, slot: usize) -> Option<Point<Real>> {
        let me = &self.fighters[slot].beast;
        let chest = me.position(&self.world, BodyPart::Chest);
        let forward = me.forward();
        let cone = self.brawl.hands.target_cone_deg.to_radians().cos();
        self.fighters
            .iter()
            .enumerate()
            .filter(|(i, f)| *i != slot && !f.eliminated)
            .filter_map(|(_, f)| {
                let head = f.beast.position(&self.world, BodyPart::Head);
                let to = head - chest;
                let flat = vector![to.x, 0.0, to.z];
                let d = flat.norm();
                (d < self.brawl.hands.target_range_m && d > 1e-3 && flat.dot(&forward) / d > cone)
                    .then_some((d, head))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, head)| head)
    }

    fn arm_command(&self, slot: usize, hand: Hand, target: Option<Point<Real>>) -> ArmCommand {
        let f = &self.fighters[slot];
        let action = &f.hands[hand as usize];
        let chest = self.world.bodies[f.beast.part(BodyPart::Chest)].position();
        let forward = chest.rotation * -Vector::z();
        let up = Vector::y();
        let side = if hand == Hand::Left { -1.0 } else { 1.0 };
        let right = chest.rotation * Vector::x() * side;
        let shoulder = chest * point![0.24 * side, 0.18, 0.0];
        // A latched palm is constrained by its joint. Let the arm fold as
        // the torso comes over the rim instead of fighting a forward reach.
        let owner = FighterId::ALL[slot];
        if self.grips.lip_anchor(owner, hand).is_some()
            || self.grips.wall_anchor(owner, hand).is_some()
        {
            return ArmCommand {
                reach: Some(-up),
                bend: 0.3,
                strength: 0.1,
                snap: 1.,
            };
        }
        if f.jump
            && action.phase == HandPhase::Reach
            && [Hand::Left, Hand::Right]
                .iter()
                .any(|&h| self.grips.wall_anchor(owner, h).is_some())
        {
            return ArmCommand {
                reach: Some((f.beast.forward() + up * 0.65).normalize()),
                bend: 0.2,
                strength: 1.,
                snap: 1.,
            };
        }
        match action.phase {
            // Cock the fist back and up beside the head, the wind-up "tell".
            HandPhase::WindUp if action.target.is_none() => ArmCommand {
                reach: Some((-forward * 0.7 - up * 0.3 + right * 0.4).normalize()),
                bend: 2.0,
                strength: 2.0,
                snap: 1.0,
            },
            HandPhase::WindUp => ArmCommand {
                reach: Some((-forward * 0.28 - up * 0.72 + right * 0.2).normalize()),
                bend: 1.3,
                strength: 2.0,
                snap: 1.0,
            },
            HandPhase::Strike => {
                let aim = action.target.unwrap_or(shoulder + forward * 0.9);
                let dir = (aim - shoulder).try_normalize(1e-4).unwrap_or(forward);
                ArmCommand {
                    reach: Some(dir),
                    bend: 0.0,
                    strength: self.brawl.hands.strike_strength * action.power,
                    snap: 1.55,
                }
            }
            HandPhase::Idle | HandPhase::Reach | HandPhase::Gripping
                if f.lift && target.is_none() =>
            {
                ArmCommand {
                    reach: Some(
                        (up + forward * (0.55 - 0.55 * f.carry.windup()) + right * 0.08)
                            .normalize(),
                    ),
                    bend: 0.18,
                    strength: self.brawl.hands.reach_strength,
                    snap: 1.,
                }
            }
            HandPhase::Reach | HandPhase::Gripping if target.is_some() => ArmCommand {
                reach: (target.unwrap() - shoulder).try_normalize(1e-4),
                bend: 0.1,
                strength: self.brawl.hands.reach_strength,
                snap: 1.4,
            },
            // Held: reach out in front at chest height to grab.
            HandPhase::Reach | HandPhase::Gripping => ArmCommand {
                reach: Some((forward - up * 0.15 + right * 0.1).normalize()),
                bend: 0.2,
                strength: self.brawl.hands.reach_strength,
                snap: 1.0,
            },
            HandPhase::Recovery | HandPhase::Idle => ArmCommand::default(),
        }
    }

    fn advance_vitals(&mut self, damage: [f32; 8]) {
        for (slot, (f, amount)) in self.fighters.iter_mut().zip(damage).enumerate() {
            if f.eliminated {
                continue;
            }
            let change = f.vitals.advance(self.tick, amount, &self.health_rules);
            let Some(phase) = change else { continue };
            match phase {
                // Knocked out: no muscle at all and every grip released (wiki
                // K.O. mechanic: limp, no actions).
                Consciousness::KnockedOut => {
                    f.active_move = None;
                    f.carry = Default::default();
                    f.beast.go_limp(&mut self.world);
                    for hand in [Hand::Left, Hand::Right] {
                        self.grips
                            .release(&mut self.world, FighterId::ALL[slot], hand);
                    }
                    for action in &mut f.hands {
                        action.clear();
                    }
                }
                Consciousness::Recovering => f.beast.revive(&mut self.world),
                _ => {}
            }
            self.changes.push((FighterId::ALL[slot], phase));
        }
    }

    /// Footstep and landing ticks for audio, derived from the ball's travel.
    fn record_steps(&mut self, falling: &[f32]) {
        for (slot, f) in self.fighters.iter_mut().enumerate() {
            if f.eliminated {
                continue;
            }
            let airborne = f.beast.stance == Stance::Airborne;
            let v = self.world.bodies[f.beast.body.ball].linvel();
            if airborne {
                f.fall_speed = f.fall_speed.max(-falling[slot]);
                continue;
            }
            if f.fall_speed > 1.5 && f.beast.stance == Stance::Standing {
                let impulse = (f.fall_speed * 40.0).min(255.0) as u8;
                f.landing = Some((self.tick, impulse));
            }
            f.fall_speed = 0.0;
            if f.beast.stance == Stance::Standing {
                f.stride += vector![v.x, v.z].norm() * crate::TICK_SECONDS;
                // One footfall per half stride, matching the waddle's cadence.
                if f.stride >= self.tuning.posture.stride_m * 0.5 {
                    f.stride = 0.0;
                    f.footstep = Some(self.tick);
                }
            }
        }
    }

    pub(crate) fn eliminate(&mut self, slot: usize) {
        let f = &mut self.fighters[slot];
        if f.eliminated {
            return;
        }
        f.eliminated = true;
        for action in &mut f.hands {
            action.clear();
        }
        f.vitals.phase = Consciousness::Eliminated;
        f.vitals.since_tick = self.tick;
        for h in f
            .beast
            .body
            .parts
            .iter()
            .chain(std::iter::once(&f.beast.body.ball))
        {
            self.world.bodies[*h].set_enabled(false);
        }
        let id = FighterId::ALL[slot];
        self.drop_grips(id);
        self.grips.release_disabled(&mut self.world);
        self.changes.retain(|(actor, _)| *actor != id);
        self.changes.push((id, Consciousness::Eliminated));
    }
}
