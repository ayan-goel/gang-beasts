use brawler_engine::{Consciousness, FighterId, MeleePhase};
use brawler_protocol::{Button, InputFrame};
use brawler_server::Room;

#[test]
fn two_same_tick_ringouts_settle_once_for_a_draw_or_a_surviving_third_fighter() {
    for count in [2, 3] {
        let mut room = Room::skyline_with_players(count).unwrap();
        while room.game().match_state().unwrap().phase == MeleePhase::Countdown {
            room.step();
        }
        // These starts account for the asymmetric spawns. Both pelvises cross the fall plane
        // in the same solve using only ordinary run inputs refreshed at 10 Hz. Once upright
        // assist and arm tone stopped sprints stumbling, both runners need the same start.
        for tick in 0..900u32 {
            let runners = [(FighterId::First, 38, -127), (FighterId::Second, 38, 127)];
            for (id, start, direction) in runners {
                if tick >= start && (tick - start).is_multiple_of(6) {
                    let run = Button::Run as u16;
                    let frame = InputFrame {
                        sequence: tick,
                        axes: [direction, 0],
                        held: run,
                        pressed: if tick == start { run } else { 0 },
                        ..Default::default()
                    };
                    room.submit(id, 1, &frame.encode().unwrap()).unwrap();
                }
            }
            for id in [FighterId::First, FighterId::Second] {
                assert_ne!(room.game().vitals(id).phase, Consciousness::Eliminated);
            }
            room.step();
            if room.game().consciousness_changes().len() == 2 {
                break;
            }
        }
        let winner = (count == 3).then_some(2);
        let scores: &[u8] = if count == 3 { &[0, 0, 1] } else { &[0, 0] };
        assert_eq!(room.game().consciousness_changes().len(), 2);
        for id in [FighterId::First, FighterId::Second] {
            assert_eq!(room.game().vitals(id).phase, Consciousness::Eliminated);
            assert!(room.game().fall_state(id).unwrap().below_plane);
        }
        if count == 3 {
            for _ in 0..30 {
                assert_eq!(room.game().match_state().unwrap().scores(), &[0, 0, 0]);
                room.step();
            }
        }
        for _ in 0..300 {
            let state = room.game().match_state().unwrap();
            assert_eq!(state.phase, MeleePhase::RoundResults);
            assert_eq!(state.winner, winner);
            assert_eq!(state.scores(), scores);
            room.step();
        }
        let next = room.game().match_state().unwrap();
        assert_eq!(next.phase, MeleePhase::Countdown);
        assert_eq!(next.round_number, 2);
        assert_eq!(next.winner, None);
        assert_eq!(next.scores(), scores);
    }
}

#[test]
fn staggered_jelly_falls_show_no_provisional_points_in_either_snapshot() {
    let seed = 17;
    let mut room = Room::jelly(2, seed, 3).unwrap();
    for _ in 0..180 {
        room.step();
    }
    let mut first_exit = None;
    let mut second_exit = None;
    for tick in 0..480u32 {
        for (id, start, direction) in [(FighterId::First, 0, -127), (FighterId::Second, 12, 127)] {
            if tick >= start && (tick - start) % 6 == 0 {
                let frame = InputFrame {
                    sequence: tick,
                    axes: [direction, 0],
                    held: Button::Run as u16,
                    ..Default::default()
                };
                room.submit(id, ((seed as u64) << 32) | 1, &frame.encode().unwrap())
                    .unwrap();
            }
        }
        room.step();
        if room.game().vitals(FighterId::First).phase == Consciousness::Eliminated {
            first_exit.get_or_insert(tick);
        }
        if room.game().vitals(FighterId::Second).phase == Consciousness::Eliminated {
            second_exit.get_or_insert(tick);
        }
        if first_exit.is_some() || second_exit.is_some() {
            let frame = room.capture().unwrap();
            for id in [FighterId::First, FighterId::Second] {
                // Assert the wire verdict, including updates between the two
                // crossings. Clients must never need to subtract a point.
                let packet = frame.for_recipient(id);
                let bytes = u16::from_le_bytes([packet[18], packet[19]]) as usize;
                let state = &packet[packet.len() - bytes..];
                assert_eq!(state[2], 255);
                assert_eq!(state[3], 2);
                assert!(state[24..].chunks_exact(24).all(|fighter| fighter[2] == 0));
            }
        }
        if room.game().match_state().unwrap().phase == MeleePhase::RoundResults {
            break;
        }
    }
    assert!((1..=30).contains(&first_exit.unwrap().abs_diff(second_exit.unwrap())));
    assert_eq!(
        room.game().match_state().unwrap().phase,
        MeleePhase::RoundResults
    );
    for _ in 0..300 {
        room.step();
    }
    let next = room.game().match_state().unwrap();
    assert_eq!(next.round_number, 2);
    assert_eq!(next.scores(), [0, 0]);
}
