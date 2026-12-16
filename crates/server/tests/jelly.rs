use brawler_engine::{FighterId, PhysicsConfig, RollingDuel};
use brawler_server::Room;

#[test]
fn server_and_local_jelly_share_tour_poses_and_arena_ticks() {
    let seed = 0x1abc4;
    let mut room = Room::jelly(2, seed, 3).unwrap();
    let mut local =
        RollingDuel::tour_match(PhysicsConfig::default(), 2, ((seed as u64) << 32) | 1, 3).unwrap();
    for _ in 0..265 {
        room.step();
        local.step();
    }
    assert_eq!(room.game().tick(), local.tick());
    assert_eq!(room.game().arena_states(), local.arena_states());
    for id in [FighterId::First, FighterId::Second] {
        assert_eq!(room.game().body_states(id), local.body_states(id));
    }
    assert!(room.capture().is_ok());
}
