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

#[test]
fn a_single_network_tap_moves_the_other_player_and_keeps_the_owner_upright() {
    use brawler_protocol::{Button, InputFrame};
    let seed = 0x101;
    let round = ((seed as u64) << 32) | 1;
    let a = FighterId::First;
    let b = FighterId::Second;
    for button in [Button::Headbutt, Button::LeftHand, Button::RightHand] {
        let mut room = Room::jelly(2, seed, 3).unwrap();
        for _ in 0..210 {
            room.step();
        }
        // Use packed axes and a tap entirely between two heartbeats. This
        // exercises the hosted edge decoder, not the local input shortcut.
        let step = |room: &mut Room, walk: bool, buttons: u16| {
            for (id, sign) in [(a, 1), (b, -1)] {
                let edge = if id == a { buttons } else { 0 };
                let packet = InputFrame {
                    sequence: room.tick() as u32,
                    tick: room.tick() as u32,
                    axes: if walk {
                        [93 * sign, -87 * sign]
                    } else {
                        [0; 2]
                    },
                    pressed: edge,
                    released: edge,
                    held: 0,
                };
                room.submit(id, round, &packet.encode().unwrap()).unwrap();
            }
            room.step();
        };
        for _ in 0..57 {
            step(&mut room, true, 0);
        }
        for _ in 0..22 {
            step(&mut room, false, 0);
        }
        let hips = |room: &Room, id| room.game().body_states(id)[2].state.position;
        let start = hips(&room, b);
        let mut hits = vec![];
        for t in 0..43 {
            step(&mut room, false, if t == 0 { button as u16 } else { 0 });
            hits.extend_from_slice(room.game().hits());
        }
        assert_eq!(
            hits.len(),
            1,
            "{button:?} {start:?} -> {:?}",
            hips(&room, b)
        );
        assert_eq!(hits[0].defender, b);
        assert!(room.game().body_states(a)[0].state.position[1] > 1.);
        let end = hips(&room, b);
        assert!((end[0] - start[0]).hypot(end[2] - start[2]) > 0.1);
    }
}

#[test]
fn only_a_deliberate_release_can_launch_an_online_carry() {
    use brawler_protocol::{Button, InputFrame};
    let seed = 0x101;
    let round = ((seed as u64) << 32) | 1;
    let hands = Button::LeftHand as u16 | Button::RightHand as u16;
    let lift = hands | Button::Lift as u16;
    for cancel in [false, true] {
        let mut room = Room::jelly(2, seed, 3).unwrap();
        for _ in 0..210 {
            room.step();
        }
        let a = FighterId::First;
        let b = FighterId::Second;
        let mut prior = 0;
        let mut step = |room: &mut Room, axes: [i8; 2], held: u16, blur: bool| {
            let frame = InputFrame {
                sequence: room.tick() as u32,
                axes,
                held,
                pressed: held & !prior,
                released: if blur { 0 } else { prior & !held },
                ..Default::default()
            };
            prior = held;
            room.submit(a, round, &frame.encode().unwrap()).unwrap();
            let other = InputFrame {
                sequence: frame.sequence,
                axes: axes.map(|x| -x),
                ..Default::default()
            };
            room.submit(b, round, &other.encode().unwrap()).unwrap();
            room.step();
        };
        for _ in 0..57 {
            step(&mut room, [93, -87], 0, false);
        }
        for _ in 0..22 {
            step(&mut room, [0; 2], 0, false);
        }
        for _ in 0..48 {
            step(&mut room, [0; 2], hands, false);
        }
        for _ in 0..45 {
            step(&mut room, [0; 2], lift, false);
        }
        let hips = |room: &Room| room.game().body_states(b)[2].state.position;
        let start = hips(&room);
        assert!(start[1] > 0.7, "{start:?}");
        step(&mut room, [0; 2], 0, cancel);
        for _ in 0..37 {
            room.step();
        }
        let end = hips(&room);
        let travel = (end[0] - start[0]).hypot(end[2] - start[2]);
        assert!(
            if cancel { travel < 1.5 } else { travel > 2.4 },
            "blur {cancel} {start:?} -> {end:?}"
        );
    }
}
