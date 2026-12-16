use super::{
    BodyPart, CharacterError, FighterId,
    duel_fighter::Fighter,
    grip_contact::{Target, nearest},
};
use crate::{
    Hand, HandPhase,
    combat::{GripBudget, GripTuning},
    physics::PhysicsWorld,
};
use rapier3d::prelude::*;

/// Share contact selection, joint ownership and fatigue while each controller
/// chooses where a reach reacts against its own support.
pub(crate) trait GripActor {
    fn parts_for_grip(&self) -> &[RigidBodyHandle; 15];
    fn hand_for_grip(&self, hand: Hand) -> crate::HandState;
    fn can_reach(&self) -> bool;
    fn stooping(&self) -> bool;
    fn opponent_gap(&self) -> f32 {
        0.
    }
    fn punch_grab(&self, hand: Hand) -> bool;
    fn brace_reach(&self, world: &mut PhysicsWorld, impulse: Vector<Real>);
}

impl GripActor for Fighter {
    fn parts_for_grip(&self) -> &[RigidBodyHandle; 15] {
        &self.bodies
    }
    fn hand_for_grip(&self, hand: Hand) -> crate::HandState {
        self.hands.state(hand)
    }
    fn can_reach(&self) -> bool {
        self.walking.grab_delay_ticks == 0
    }
    fn stooping(&self) -> bool {
        self.hands.stoop
    }
    fn punch_grab(&self, hand: Hand) -> bool {
        self.hands.punch_grab(hand)
    }
    fn brace_reach(&self, world: &mut PhysicsWorld, impulse: Vector<Real>) {
        let planted = self.walking.state.feet;
        let count = planted.iter().filter(|&&down| down).count();
        if count == 0 {
            world.bodies[self.bodies[BodyPart::Chest.index()]].apply_impulse(impulse, true);
            return;
        }
        for (part, down) in [BodyPart::LeftFoot, BodyPart::RightFoot]
            .into_iter()
            .zip(planted)
        {
            if down {
                world.bodies[self.bodies[part.index()]].apply_impulse(impulse / count as f32, true);
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GripState {
    pub target: FighterId,
    pub region: BodyPart,
    pub load_n: f32,
    pub created_tick: u64,
    pub hand_anchor: [f32; 3],
    pub target_anchor: [f32; 3],
}

struct Attachment {
    attack_id: u64,
    joint: ImpulseJointHandle,
    target: Target,
    target_body: RigidBodyHandle,
    ledge: bool,
    wall: bool,
    created_tick: u64,
    load_n: f32,
    hand_anchor: [f32; 3],
    target_anchor: [f32; 3],
}
// Count uninterrupted time on each surface across hand swaps. A hand on a second
// platform keeps its own timer, so losing one hold does not break the other.
#[derive(Default, Clone, Copy)]
struct HangTime([Option<(u16, u16)>; 2]);

impl HangTime {
    const LIMIT: u16 = (20.0 / crate::TICK_SECONDS) as u16;

    fn advance(&mut self, surfaces: [Option<u16>; 2]) -> [bool; 2] {
        self.0 = surfaces.map(|surface| {
            let surface = surface?;
            let age = self
                .0
                .iter()
                .flatten()
                .find(|(id, _)| *id == surface)
                .map_or(1, |(_, age)| age.saturating_add(1));
            Some((surface, age))
        });
        self.0
            .map(|entry| entry.is_some_and(|(_, age)| age >= Self::LIMIT))
    }
}

pub(crate) struct Grips {
    slots: Vec<[Option<Attachment>; 2]>,
    budgets: Vec<GripBudget>,
    hang_time: Vec<HangTime>,
    failed_attacks: Vec<[Option<u64>; 2]>,
    tuning: GripTuning,
}

impl Grips {
    pub fn new(count: usize) -> Result<Self, CharacterError> {
        let tuning = GripTuning::bundled()?;
        Ok(Self {
            slots: (0..count).map(|_| Default::default()).collect(),
            budgets: (0..count).map(|_| GripBudget::new(&tuning.costs)).collect(),
            hang_time: vec![HangTime::default(); count],
            failed_attacks: vec![[None; 2]; count],
            tuning,
        })
    }

    pub fn stamina(&self, owner: FighterId) -> f32 {
        self.budgets[owner as usize].stamina
    }

    pub fn stamina_mut(&mut self, owner: FighterId) -> &mut f32 {
        &mut self.budgets[owner as usize].stamina
    }
    pub fn mantle_tuning(&self) -> crate::combat::MantleTuning {
        self.tuning.mantle
    }
    pub fn spend_pull(&mut self, owner: FighterId) -> bool {
        let stamina = &mut self.budgets[owner as usize].stamina;
        let cost = self.tuning.mantle.stamina_per_s * crate::TICK_SECONDS;
        let enough = *stamina >= cost;
        *stamina = (*stamina - cost).max(0.);
        enough
    }
    pub fn settle(
        &mut self,
        world: &mut PhysicsWorld,
        iterations: usize,
        supported_walk_fraction: impl Fn(FighterId, &PhysicsWorld) -> Option<f32>,
    ) {
        for &owner in &FighterId::ALL[..self.slots.len()] {
            let id = owner as usize;
            let loads = self.slots[id].each_ref().map(|slot| {
                let grip = slot.as_ref()?;
                let joint = world
                    .impulse_joints
                    .get(grip.joint)
                    .expect("owned grip joint");
                Some(if grip.ledge {
                    super::grip_joint::ledge_load(world, joint, iterations)
                } else {
                    super::grip_joint::force(&joint.data, iterations)
                })
            });
            let ledges = self.slots[id]
                .each_ref()
                .map(|a| a.as_ref().is_some_and(|g| g.ledge));
            let support = supported_walk_fraction(owner, world);
            let surfaces = self.slots[id].each_ref().map(|slot| {
                let grip = slot.as_ref()?;
                match grip.target {
                    Target::Arena(surface) if grip.ledge && support.is_none() => Some(surface),
                    _ => None,
                }
            });
            let expired = self.hang_time[id].advance(surfaces);
            let broken = self.budgets[id].advance(loads, &self.tuning.costs, ledges, support);
            for hand in [Hand::Left, Hand::Right] {
                let side = hand as usize;
                if broken[side] || expired[side] {
                    self.break_grip(world, owner, hand);
                } else if let Some(grip) = &mut self.slots[id][side] {
                    grip.load_n = self.budgets[id].force(side);
                }
            }
        }
    }

    pub fn state(&self, owner: FighterId, hand: Hand) -> Option<GripState> {
        let a = self.slots[owner as usize][hand as usize].as_ref()?;
        let Target::Fighter(target, region) = a.target else {
            return None;
        };
        Some(GripState {
            target,
            region,
            load_n: a.load_n,
            created_tick: a.created_tick,
            hand_anchor: a.hand_anchor,
            target_anchor: a.target_anchor,
        })
    }
    pub fn lip_anchor(
        &self,
        owner: FighterId,
        hand: Hand,
    ) -> Option<(u16, RigidBodyHandle, Point<Real>)> {
        let a = self.slots[owner as usize][hand as usize].as_ref()?;
        match a.target {
            Target::Arena(id) if a.ledge && !a.wall => {
                Some((id, a.target_body, a.target_anchor.into()))
            }
            _ => None,
        }
    }
    pub fn wall_anchor(
        &self,
        owner: FighterId,
        hand: Hand,
    ) -> Option<(u16, RigidBodyHandle, Point<Real>)> {
        let grip = self.slots[owner as usize][hand as usize].as_ref()?;
        match grip.target {
            Target::Arena(id) if grip.wall => {
                Some((id, grip.target_body, grip.target_anchor.into()))
            }
            _ => None,
        }
    }
    pub fn arena_target(&self, owner: FighterId, hand: Hand) -> Option<u16> {
        match self.slots[owner as usize][hand as usize].as_ref()?.target {
            Target::Arena(id) => Some(id),
            Target::Fighter(..) => None,
        }
    }
    pub fn attached(&self, owner: FighterId, hand: Hand) -> bool {
        self.slots[owner as usize][hand as usize].is_some()
    }
    pub fn release_disabled(&mut self, world: &mut PhysicsWorld) {
        for &owner in &FighterId::ALL[..self.slots.len()] {
            for hand in [Hand::Left, Hand::Right] {
                if self.slots[owner as usize][hand as usize]
                    .as_ref()
                    .is_some_and(|a| !world.bodies[a.target_body].is_enabled())
                {
                    self.release(world, owner, hand);
                }
            }
        }
    }
    pub fn break_grip(&mut self, world: &mut PhysicsWorld, owner: FighterId, hand: Hand) {
        let side = hand as usize;
        if let Some(grip) = &self.slots[owner as usize][side] {
            self.failed_attacks[owner as usize][side] = Some(grip.attack_id);
            self.release(world, owner, hand);
        }
    }
    pub fn release(&mut self, world: &mut PhysicsWorld, owner: FighterId, hand: Hand) {
        if let Some(grip) = self.slots[owner as usize][hand as usize].take() {
            // Removing only the constraint preserves both bodies' integrated momentum.
            world.impulse_joints.remove(grip.joint, true);
        }
    }
    /// Pull each reaching, unattached hand toward the nearest opponent surface.
    ///
    /// Grips need palm contact within `reach_gap_m`, but a held reach pose is a
    /// fixed forward pose, so two upright fighters standing a fist apart never
    /// touched and a grab only landed when one of them toppled forward. Within
    /// `range_m`, the hand gains velocity toward the target up to `speed_m_s`,
    /// capped per tick. The reacher's own feet (or chest, in the air) take the
    /// equal and opposite impulse, so the assist adds no net momentum.
    pub fn assist_reach(
        &self,
        world: &mut PhysicsWorld,
        fighters: &[impl GripActor],
        active: impl Fn(FighterId) -> bool,
    ) {
        let assist = self.tuning.reach_assist;
        if assist.range_m <= 0. || assist.impulse_cap_n_s <= 0. {
            return;
        }
        for &owner in &FighterId::ALL[..self.slots.len()] {
            if !active(owner) || self.budgets[owner as usize].stamina <= 0. {
                continue;
            }
            let fighter = &fighters[owner as usize];
            if !fighter.can_reach() {
                continue;
            }
            for hand in [Hand::Left, Hand::Right] {
                if self.slots[owner as usize][hand as usize].is_some()
                    || fighter.hand_for_grip(hand).phase != HandPhase::Reach
                {
                    continue;
                }
                let collider =
                    world.bodies[fighter.parts_for_grip()[hand.body().index()]].colliders()[0];
                // Opponents only: ledges and props already have their own reach aim.
                // A stooping hand has further to go to a body on the floor.
                let range = if fighter.stooping() {
                    assist.range_m.max(assist.stoop_range_m)
                } else {
                    assist.range_m
                };
                let Some(c) = nearest(world, collider, owner, fighters, None, range, false) else {
                    continue;
                };
                let fist = fighter.parts_for_grip()[hand.body().index()];
                let body = &world.bodies[fist];
                let Some(dir) = (c.point - body.center_of_mass()).try_normalize(1e-4) else {
                    continue;
                };
                // Only add speed toward the target; never brake a hand already closing.
                let closing = body.linvel().dot(&dir);
                let impulse =
                    (body.mass() * (assist.speed_m_s - closing)).clamp(0., assist.impulse_cap_n_s);
                if impulse == 0. {
                    continue;
                }
                world.bodies[fist].apply_impulse(dir * impulse, true);
                // React through planted feet so the trunk can lean into the grab,
                // as a person steps into a reach; a chest reaction held the body
                // back and left a fully extended arm a few centimeters short.
                fighter.brace_reach(world, -dir * impulse);
            }
        }
    }

    pub fn acquire(
        &mut self,
        world: &mut PhysicsWorld,
        fighters: &[impl GripActor],
        arena: Option<&crate::arena::Skyline>,
        tick: u64,
        climbing: impl Fn(FighterId) -> bool,
    ) {
        for &owner in &FighterId::ALL[..self.slots.len()] {
            let fighter = &fighters[owner as usize];
            if !fighter.can_reach() {
                continue;
            }
            for hand in [Hand::Left, Hand::Right] {
                let state = fighter.hand_for_grip(hand);
                if self.slots[owner as usize][hand as usize].is_some()
                    || state.phase != HandPhase::Reach
                    || self.failed_attacks[owner as usize][hand as usize] == Some(state.attack_id)
                    || self.budgets[owner as usize].stamina <= 0.
                {
                    continue;
                }
                let opposite = if hand == Hand::Left {
                    Hand::Right
                } else {
                    Hand::Left
                };
                // Once the other palm holds the lip, a lower wall anchor would
                // pin the climber below the landing during the final pull.
                let climbing_wall = climbing(owner) && self.lip_anchor(owner, opposite).is_none();
                let collider =
                    world.bodies[fighter.parts_for_grip()[hand.body().index()]].colliders()[0];
                let Some(c) = nearest(
                    world,
                    collider,
                    owner,
                    fighters,
                    arena,
                    self.tuning.reach_gap_m,
                    climbing_wall,
                )
                .or_else(|| {
                    // A near miss may catch a fighter, never a prop or a wall.
                    // The same occlusion test still rejects intervening solids.
                    let gap = fighter.opponent_gap();
                    if gap <= self.tuning.reach_gap_m {
                        return None;
                    }
                    nearest(world, collider, owner, fighters, None, gap, false)
                }) else {
                    continue;
                };
                let fist = fighter.parts_for_grip()[hand.body().index()];
                let a = world.bodies[fist]
                    .position()
                    .inverse_transform_point(&c.point);
                let b = world.bodies[c.body]
                    .position()
                    .inverse_transform_point(&c.point);
                // While hoisting, let the free palm pass its old low contact. A new joint
                // can form only after that palm physically reaches a higher patch of wall.
                let other = self.wall_anchor(owner, opposite);
                if c.wall
                    && climbing(owner)
                    && other.is_some_and(|(object, body, anchor)| {
                        let top = arena.expect("wall grip requires arena").definition.objects
                            [usize::from(object - 1)]
                        .half[1];
                        let extra = if fighter.punch_grab(hand) {
                            self.tuning.mantle.punch_grab_height_m
                        } else {
                            0.
                        };
                        body == c.body && b.y < (anchor.y + 0.12 + extra).min(top - 0.09)
                    })
                {
                    continue;
                }
                let ledge = c.wall
                    || match c.target {
                        Target::Arena(id) => arena.is_some_and(|a| a.is_lip(id)),
                        Target::Fighter(..) => false,
                    };
                let mut joint = super::grip_joint::spring(a, b, &self.tuning);
                if ledge {
                    super::grip_joint::limit_slip(&mut joint, self.tuning.reach_gap_m);
                }
                let handle = world.impulse_joints.insert(fist, c.body, joint, true);
                self.slots[owner as usize][hand as usize] = Some(Attachment {
                    attack_id: state.attack_id,
                    joint: handle,
                    target: c.target,
                    target_body: c.body,
                    ledge,
                    wall: c.wall,
                    created_tick: tick,
                    load_n: 0.,
                    hand_anchor: a.coords.into(),
                    target_anchor: b.coords.into(),
                });
            }
        }
    }
}

#[cfg(test)]
mod hang_tests {
    use super::HangTime;

    #[test]
    fn the_same_wall_times_out_across_hand_swaps_and_grounding_resets_it() {
        let mut timer = HangTime::default();
        for _ in 1..HangTime::LIMIT {
            assert_eq!(timer.advance([Some(5), None]), [false; 2]);
        }
        assert_eq!(timer.advance([Some(7), Some(5)]), [false, true]);
        assert_eq!(timer.advance([None, None]), [false; 2]);
        assert_eq!(timer.advance([Some(5), Some(5)]), [false; 2]);
    }
}
