//! Native acceptance for melee on beast bodies.

use super::*;

pub(super) fn duel() -> Duel {
    Duel::new(PhysicsConfig::from_json(include_str!("../../../../config/physics.json")).unwrap())
        .unwrap()
}

pub(super) const A: FighterId = FighterId::First;
pub(super) const B: FighterId = FighterId::Second;

pub(super) fn run(game: &mut Duel, ticks: u32) {
    for _ in 0..ticks {
        game.step();
    }
}

fn tap(game: &mut Duel, who: FighterId, hand: Hand) {
    game.set_hand(who, hand, true);
    game.step();
    game.set_hand(who, hand, false);
}

#[test]
fn facing_pair_stands_quietly_without_damage() {
    let mut game = duel();
    run(&mut game, 300);
    for id in [A, B] {
        assert_eq!(game.stance(id), Stance::Standing);
        assert_eq!(game.vitals(id).health, 100.0, "idle contact damaged {id:?}");
    }
}

#[test]
fn a_tapped_punch_lands_and_rocks_the_target() {
    let mut game = duel();
    run(&mut game, 60);
    let head = game.fighters[1].beast.position(&game.world, BodyPart::Head);
    tap(&mut game, A, Hand::Left);
    let mut landed = None;
    let mut sway = 0.0f32;
    for _ in 0..40 {
        game.step();
        if landed.is_none() {
            landed = game.hits().first().copied();
        }
        let now = game.fighters[1].beast.position(&game.world, BodyPart::Head);
        sway = sway.max((now - head).xz().norm());
    }
    let hit = landed.expect("the punch should land");
    println!(
        "punch hit {:?} damage {:.1} sway {:.2}",
        hit.region, hit.damage, sway
    );
    assert_eq!(hit.defender, B);
    assert!(
        matches!(hit.region, BodyPart::Head | BodyPart::Chest),
        "landed on {:?}",
        hit.region
    );
    assert!(
        game.vitals(B).health < 97.0,
        "health {}",
        game.vitals(B).health
    );
    assert!(sway > 0.05, "the head should rock back, moved {sway}");
}

#[test]
fn spaced_punches_knock_out_then_the_beast_gets_up() {
    let mut game = duel();
    run(&mut game, 60);
    let mut knocked_at = None;
    for round in 0..14 {
        // Pursue the opponent after each hit. Walking straight ahead eventually
        // puts the opponent behind the attacker and turns this into a miss test.
        let to = game.fighters[1]
            .beast
            .position(&game.world, BodyPart::Chest)
            - game.fighters[0]
                .beast
                .position(&game.world, BodyPart::Chest);
        let axis = to.xz().normalize() * if to.xz().norm() > 0.66 { 0.55 } else { 0.22 };
        game.set_input(A, [axis.x, axis.y], false).unwrap();
        tap(
            &mut game,
            A,
            if round % 2 == 0 {
                Hand::Left
            } else {
                Hand::Right
            },
        );
        run(&mut game, 12);
        game.set_input(A, [0.0, 0.0], false).unwrap();
        run(&mut game, 24);
        if game.vitals(B).phase == Consciousness::KnockedOut {
            knocked_at = Some(game.tick());
            break;
        }
    }
    let knocked = knocked_at.expect("a string of punches should knock the target out");
    assert_eq!(game.stance(B), Stance::Limp);
    run(&mut game, 120);
    let down = game.fighters[1]
        .beast
        .position(&game.world, BodyPart::Pelvis)
        .y;
    assert!(
        down < 0.4,
        "knocked-out beast should lie down, pelvis {down}"
    );
    let mut woke = None;
    for _ in 0..600 {
        game.step();
        if game.stance(B) == Stance::Standing {
            woke = Some(game.tick());
            break;
        }
    }
    let woke = woke.expect("the beast should get up after its knockout");
    println!("knocked out at {knocked}, standing at {woke}");
}

#[test]
fn mashing_deals_less_than_spacing() {
    let total = |gap: u32| {
        let mut game = duel();
        run(&mut game, 60);
        for i in 0..4 {
            tap(
                &mut game,
                A,
                if i % 2 == 0 { Hand::Left } else { Hand::Right },
            );
            run(&mut game, gap);
        }
        run(&mut game, 30);
        100.0 - game.vitals(B).health
    };
    let mashed = total(6);
    let spaced = total(40);
    println!("mashed {mashed:.1} spaced {spaced:.1}");
    assert!(spaced > mashed, "spaced {spaced} mashed {mashed}");
}

#[test]
fn a_knocked_out_beast_takes_no_damage() {
    let mut game = duel();
    run(&mut game, 30);
    game.fighters[1].vitals.health = 1.0;
    tap(&mut game, A, Hand::Left);
    run(&mut game, 30);
    assert_eq!(game.vitals(B).phase, Consciousness::KnockedOut);
    tap(&mut game, A, Hand::Right);
    run(&mut game, 30);
    assert_eq!(game.vitals(B).health, 0.0);
}

#[test]
fn both_hands_can_land_once_without_reaching_across_a_gap() {
    for hand in [Hand::Left, Hand::Right] {
        for gap in [0.6, 0.7, 1.3] {
            let mut game = duel();
            for (slot, f) in game.fighters.iter().enumerate() {
                let dz = (gap - 0.7) * (0.5 - slot as f32);
                for h in f.beast.body.parts.iter().chain([&f.beast.body.ball]) {
                    let rb = &mut game.world.bodies[*h];
                    rb.set_translation(*rb.translation() + Vector::z() * dz, true);
                }
            }
            run(&mut game, 60);
            let mut hits = vec![];
            tap(&mut game, A, hand);
            for _ in 0..28 {
                game.step();
                hits.extend_from_slice(game.hits());
            }
            assert_eq!(
                hits.len(),
                usize::from(gap < 1.),
                "{hand:?} at {gap} m: {hits:?}"
            );
            if let Some(hit) = hits.first() {
                assert!(hit.closing_speed > 0. && hit.energy_j > 0.);
                assert!((100.0 - game.vitals(B).health - hit.damage).abs() < 0.01);
            }
        }
    }
}

#[test]
fn a_sustained_grab_input_never_throws_a_punch() {
    let mut game = duel();
    run(&mut game, 60);
    game.set_hand(A, Hand::Right, true);
    for _ in 0..35 {
        game.step();
        assert_ne!(game.hand_state(A, Hand::Right).phase, HandPhase::Strike);
        assert!(game.hits().is_empty());
    }
    assert_eq!(game.hand_state(A, Hand::Right).phase, HandPhase::Gripping);
}

#[test]
fn arena_counts_only_a_ring_out_and_preserves_the_winner() {
    let mut game = Duel::skyline_match(
        PhysicsConfig::from_json(include_str!("../../../../config/physics.json")).unwrap(),
    )
    .unwrap();
    run(&mut game, 180);
    assert_eq!(game.tick(), 0);
    run(&mut game, 120);
    assert_eq!(game.stance(A), Stance::Standing);
    assert_eq!(game.stance(B), Stance::Standing);
    game.advance_vitals([100., 0., 0., 0., 0., 0., 0., 0.]);
    game.step();
    assert_eq!(
        game.match_state().unwrap().phase,
        crate::MeleePhase::Playing
    );
    let f = &game.fighters[0];
    for h in f.beast.body.parts.iter().chain([&f.beast.body.ball]) {
        let rb = &mut game.world.bodies[*h];
        rb.set_translation(*rb.translation() - Vector::y() * 30., true);
    }
    game.step();
    assert_eq!(game.match_state().unwrap().scores(), &[0, 0]);
    run(&mut game, crate::melee::DRAW_TICKS.into());
    let result = game.match_state().unwrap();
    assert_eq!(result.phase, crate::MeleePhase::RoundResults);
    assert_eq!(result.winner, Some(1));
    assert_eq!(result.scores(), &[0, 1]);
    run(&mut game, 300);
    assert_eq!(game.match_state().unwrap().scores(), &[0, 1]);
    assert_eq!(
        game.match_state().unwrap().phase,
        crate::MeleePhase::Countdown
    );
}

#[test]
fn short_jump_taps_survive_between_ticks_unless_focus_is_lost() {
    for cancel in [true, false] {
        let mut game = duel();
        run(&mut game, 30);
        game.set_jump(A, true);
        game.set_jump(A, false);
        if cancel {
            game.clear_jump(A);
        }
        run(&mut game, 10);
        assert_eq!(game.stance(A) == Stance::Airborne, !cancel);
    }
}

#[test]
fn a_tapped_headbutt_lands_once_and_has_recovery() {
    let mut game = duel();
    run(&mut game, 60);
    game.set_headbutt(A, true);
    game.set_headbutt(A, false);
    let mut hits = Vec::new();
    for tick in 0..40 {
        game.step();
        if tick == 12 {
            game.set_headbutt(A, true);
            game.set_headbutt(A, false);
        }
        hits.extend_from_slice(game.hits());
    }
    assert_eq!(hits.len(), 1, "{hits:?}");
    let hit = hits[0];
    assert_eq!(hit.source, StrikeSource::Headbutt);
    assert_eq!(hit.defender, B);
    assert!(hit.damage > 14. && hit.energy_j > 0.);
}

#[test]
fn kick_moves_a_foot_forward_and_registers_a_real_contact() {
    let mut game = duel();
    run(&mut game, 60);
    game.set_kick(A, true);
    game.set_kick(A, false);
    let mut reach = 0.0f32;
    let mut hits = vec![];
    for _ in 0..40 {
        game.step();
        let fighter = &game.fighters[0].beast;
        for foot in [BodyPart::LeftFoot, BodyPart::RightFoot] {
            reach = reach.max(
                (fighter.position(&game.world, foot)
                    - fighter.position(&game.world, BodyPart::Pelvis))
                .dot(&fighter.forward()),
            );
        }
        hits.extend_from_slice(game.hits());
    }
    assert!(reach > 0.25, "only reached {reach}");
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0].source, StrikeSource::Kick);
    assert_eq!(hits[0].defender, B);
}

#[test]
fn a_jump_kick_drives_both_feet_and_registers_one_airborne_hit() {
    let mut game = duel();
    run(&mut game, 60);
    game.set_jump(A, true);
    run(&mut game, 6);
    game.set_jump(A, false);
    game.set_kick(A, true);
    let mut hits = vec![];
    let mut extension = 0.0_f32;
    for _ in 0..34 {
        game.step();
        let f = &game.fighters[0].beast;
        let hip = f.position(&game.world, BodyPart::Pelvis);
        let both = [BodyPart::LeftFoot, BodyPart::RightFoot]
            .map(|part| (f.position(&game.world, part) - hip).dot(&f.forward()));
        extension = extension.max(both[0].min(both[1]));
        hits.extend_from_slice(game.hits());
    }
    assert!(extension > 0.22, "both feet only extended {extension}");
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0].source, StrikeSource::Dropkick);
    assert_eq!(hits[0].defender, B);
}

#[test]
fn a_missed_dropkick_lands_on_the_back_then_recovers() {
    let mut game = Duel::skyline(PhysicsConfig::default()).unwrap();
    run(&mut game, 45);
    game.set_jump(A, true);
    run(&mut game, 8);
    game.set_kick(A, true);
    run(&mut game, 42);
    assert_eq!(game.stance(A), Stance::Down);
    game.set_kick(A, false);
    game.set_jump(A, false);
    run(&mut game, 300);
    assert_eq!(game.stance(A), Stance::Standing);
    assert_eq!(game.vitals(B).health, 100.);
}

#[test]
fn ten_stage_tour_respects_fixed_picks_and_shuffles_without_repeats() {
    let mut visited = std::collections::HashSet::new();
    for round in 1..=10 {
        let random = crate::MapDefinition::jelly_round(0x59a80, round).unwrap();
        assert!(visited.insert(random.id));
        let id = crate::JELLY_STAGES[(round - 1) as usize];
        for repeat in [1, 2, 12] {
            let picked = crate::MapDefinition::jelly_round(0x59a80 + round, repeat).unwrap();
            assert_eq!(picked.id, id);
        }
    }
    assert!(crate::MapDefinition::jelly_round(15, 1).is_err());
    assert!(crate::MapDefinition::jelly_round(1, 0).is_err());
}

#[test]
fn jelly_stage_spawns_and_hazards_run_for_full_rosters() {
    for (i, id) in crate::JELLY_STAGES.into_iter().enumerate() {
        let mut game =
            Duel::tour_match(PhysicsConfig::default(), 8, ((i as u64 + 1) << 32) | 1, 5).unwrap();
        run(&mut game, 240);
        assert_eq!(game.map_definition().unwrap().id, id);
        assert_eq!(game.match_state().unwrap().wins(), 5);
        for &slot in game.fighter_ids() {
            assert_eq!(
                game.vitals(slot).phase,
                Consciousness::Active,
                "{id} {slot:?}"
            );
            assert_eq!(game.stance(slot), Stance::Standing, "{id} {slot:?}");
        }
        let before = game.arena_states();
        let at = game
            .map_definition()
            .unwrap()
            .tour
            .as_ref()
            .map(|t| t.motions.iter().map(|m| m.start).max().unwrap() + 45)
            .unwrap_or(7250);
        game.tick = u64::from(at);
        game.step();
        assert_ne!(before, game.arena_states(), "{id} needs a transformation");
        assert!(
            game.arena_states()
                .iter()
                .all(|o| o.position.iter().all(|v| v.is_finite()))
        );
    }
}

#[test]
fn shuffled_rounds_change_map_preserve_scores_and_release_grips() {
    let mut game = Duel::tour_match(PhysicsConfig::default(), 2, (0x3fa0u64 << 32) | 1, 3).unwrap();
    let mut stages = std::collections::HashSet::new();
    for score in 1..=3 {
        run(&mut game, 180);
        assert!(stages.insert(game.map_definition().unwrap().id.clone()));
        game.step_with_forfeits(2);
        run(&mut game, 300);
        let result = game.match_state().unwrap();
        assert_eq!(result.scores(), &[score, 0]);
        let expected = if score == 3 {
            crate::MeleePhase::MatchResults
        } else {
            crate::MeleePhase::Countdown
        };
        assert_eq!(result.phase, expected);
        assert!(game.grip(A, Hand::Left).is_none());
    }
}

#[test]
fn stranded_swimmer_uses_up_breath_and_scores_a_single_elimination() {
    let mut game = Duel::tour_match(PhysicsConfig::default(), 2, (3u64 << 32) | 1, 3).unwrap();
    run(&mut game, 210);
    let f = &game.fighters[0];
    for h in f.beast.body.parts.iter().chain([&f.beast.body.ball]) {
        let rb = &mut game.world.bodies[*h];
        rb.set_translation(*rb.translation() + Vector::x() * 18., true);
    }
    run(&mut game, 90);
    assert_eq!(
        game.match_state().unwrap().phase,
        crate::MeleePhase::Playing
    );
    for _ in 0..1500 {
        if game.match_state().unwrap().phase != crate::MeleePhase::Playing {
            break;
        }
        game.step();
    }
    assert_eq!(game.vitals(A).phase, Consciousness::Eliminated);
    assert_eq!(game.match_state().unwrap().scores(), &[0, 1]);
}
