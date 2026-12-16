//! Both room types use the same admission, tick, reconnect and snapshot code.
//! Only the authoritative simulation differs for existing classic rooms.

use brawler_engine::{
    ArenaBodyState, CharacterError, Consciousness, Duel, FallState, FighterId, GripState, Hand,
    HandState, MeleeState, RagdollBodyState, RollingDuel, SkylineEvent, StrikeHit, Vitals,
};

pub enum RoomGame {
    Classic(Box<Duel>),
    Jelly(Box<RollingDuel>),
}

// Forward the shared interface without requiring a second copy of the room
// lifecycle or a mutable reference that could replace a running game.
macro_rules! forward {
    ($($name:ident ( $receiver:ident $(,$arg:ident:$ty:ty)*) -> $ret:ty;)*) => {$(
        pub fn $name(&$receiver, $($arg:$ty),*) -> $ret {
            match $receiver {
                RoomGame::Classic(game) => game.$name($($arg),*),
                RoomGame::Jelly(game) => game.$name($($arg),*),
            }
        }
    )*};
}
macro_rules! mutate {
    ($($name:ident ( $receiver:ident $(,$arg:ident:$ty:ty)*) -> $ret:ty;)*) => {$(
        pub fn $name(&mut $receiver, $($arg:$ty),*) -> $ret {
            match $receiver {
                RoomGame::Classic(game) => game.$name($($arg),*),
                RoomGame::Jelly(game) => game.$name($($arg),*),
            }
        }
    )*};
}
impl RoomGame {
    forward! {
        fighter_ids(self) -> &'static [FighterId];
        match_state(self) -> Option<&MeleeState>;
        tick(self) -> u64;
        hits(self) -> &[StrikeHit];
        arena_events(self) -> &[SkylineEvent];
        arena_states(self) -> Vec<ArenaBodyState>;
        body_states(self,id:FighterId) -> Vec<RagdollBodyState>;
        vitals(self,id:FighterId) -> Vitals;
        fall_state(self,id:FighterId) -> Option<FallState>;
        hand_state(self,id:FighterId,h:Hand) -> HandState;
        arena_grip(self,id:FighterId,h:Hand) -> Option<u16>;
        grip(self,id:FighterId,h:Hand) -> Option<GripState>;
        stamina(self,id:FighterId) -> f32;
        last_footstep(self,id:FighterId) -> Option<u64>;
        last_landing(self,id:FighterId) -> Option<(u64,u8)>;
        consciousness_changes(self) -> &[(FighterId,Consciousness)];
    }
    mutate! {
        start_next_round(self,prior:&[Option<FighterId>]) -> Result<(),CharacterError>;
        step_with_forfeits(self,mask:u8) -> ();
        set_input(self,id:FighterId,axis:[f32;2],run:bool) -> Result<(),CharacterError>;
        set_lift(self,id:FighterId,held:bool) -> ();
        set_jump(self,id:FighterId,held:bool) -> ();
        set_headbutt(self,id:FighterId,held:bool) -> ();
        set_kick(self,id:FighterId,held:bool) -> ();
        set_hand(self,id:FighterId,h:Hand,held:bool) -> ();
        clear_hands(self,id:FighterId) -> ();
        clear_headbutt(self,id:FighterId) -> ();
        clear_jump(self,id:FighterId) -> ();
        clear_kick(self,id:FighterId) -> ();
    }
}
