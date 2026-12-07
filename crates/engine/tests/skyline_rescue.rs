use brawler_engine::{BodyPart, Duel, FighterId, Hand, MeleePhase, PhysicsConfig};

const CORAL: FighterId = FighterId::First;
const HANDS: [Hand; 2] = [Hand::Left, Hand::Right];

fn hips(game: &Duel) -> [f32; 3] {
    game.body_states(CORAL)[BodyPart::Pelvis.index()]
        .state
        .position
}

fn rescue(reach: u64, delay: u64) -> Result<(), &'static str> {
    let mut game = Duel::skyline_match(PhysicsConfig::default()).unwrap();
    for _ in 0..180 {
        game.step();
    }
    let mut caught = None;
    for tick in 0..7750 {
        match tick {
            6800 => game.set_input(CORAL, [-1., 0.], false).unwrap(),
            7050 => game.set_input(CORAL, [1., 0.], false).unwrap(),
            7078 => game.set_input(CORAL, [0., 0.], false).unwrap(),
            t if t == reach => HANDS.iter().for_each(|&h| game.set_hand(CORAL, h, true)),
            _ => {}
        }
        if tick >= 7200 {
            let held = HANDS.iter().any(|&h| game.arena_grip(CORAL, h) == Some(1));
            if held {
                caught.get_or_insert(tick);
            }
            if caught.is_some_and(|start| tick == start + delay) {
                let [x, y, _] = hips(&game);
                if !held || x >= -10. || y >= 0. {
                    return Err("no hanging catch at pull");
                }
                game.set_jump(CORAL, true);
            }
        }
        game.step();
    }
    if caught.is_none() {
        return Err("missed roof");
    }
    let [x, y, _] = hips(&game);
    if x <= -10. || y <= 0.55 || HANDS.iter().any(|&h| game.arena_grip(CORAL, h).is_some()) {
        return Err("did not climb onto roof with hands free");
    }
    game.clear_hands(CORAL);
    game.clear_jump(CORAL);
    game.set_input(CORAL, [1., 0.], false).unwrap();
    for _ in 0..90 {
        game.step();
    }
    let round = game.match_state().unwrap();
    if hips(&game)[0] < x + 0.8 || round.phase != MeleePhase::Playing || round.round_number != 1 {
        return Err("did not resume walking in round one");
    }
    Ok(())
}

#[test]
fn standard_west_rescue_succeeds_across_reach_and_pull_timings() {
    let mut misses = Vec::new();
    // Keep every recorded input timing, including the inverted landing at (7164, 70).
    for reach in [7150, 7157, 7164, 7171] {
        for delay in [25, 40, 55, 70, 85] {
            if let Err(reason) = rescue(reach, delay) {
                misses.push((reach, delay, reason));
            }
        }
    }
    eprintln!(
        "Skyline rescue: {}/20 successful, misses {misses:?}",
        20 - misses.len()
    );
    assert!(misses.is_empty(), "failed west roof transfers: {misses:?}");
}

#[test]
fn a_braced_palm_can_bear_one_fighter_until_a_delayed_pull() {
    let mut game = Duel::tour_match(PhysicsConfig::default(), 2, (4_u64 << 32) | 1, 3).unwrap();
    while game.match_state().unwrap().phase != MeleePhase::Playing {
        game.step();
    }
    let mut returning = false;
    let mut parked = false;
    let mut hanging = None;
    for tick in 0..7750 {
        let [x, y, _] = hips(&game);
        if (6600..7200).contains(&tick) && tick % 2 == 0 {
            // Replay the online approach using the published positions and quantized axes.
            returning |= x <= -10.76;
            parked |= returning && x >= -10.5;
            let dx = if parked {
                0.
            } else if returning {
                ((-10.5 - x) * 2.).clamp(0.12, 0.8)
            } else {
                -1.
            };
            game.set_input(CORAL, [(dx * 127.).round() / 127., 0.], false)
                .unwrap();
        }
        if tick == 7132 {
            game.set_hand(CORAL, Hand::Left, true);
        }
        if tick == 7134 {
            game.set_hand(CORAL, Hand::Right, true);
        }
        let gripping = HANDS.iter().any(|&h| game.arena_grip(CORAL, h) == Some(1));
        if tick >= 7200 && gripping && y < -0.4 && x < -10. {
            hanging.get_or_insert(tick);
        }
        if hanging.is_some_and(|start| tick == start + 90) {
            assert!(gripping, "the palm lost a sustainable load before pull-up");
            game.set_jump(CORAL, true);
        }
        if hanging.is_some() && !gripping && x > -9.8 && y > 0.6 {
            game.clear_jump(CORAL);
            game.clear_hands(CORAL);
            game.set_input(CORAL, [1., 0.], false).unwrap();
            for _ in 0..90 {
                game.step();
            }
            assert!(hips(&game)[0] > x + 0.8);
            return;
        }
        game.step();
    }
    panic!("did not recover onto the roof");
}
