use super::*;
use crate::BodyPart;

fn facing_fighters(distance: f32) -> Duel {
    let mut duel = Duel::new(PhysicsConfig::default()).unwrap();
    for (slot, sign) in [1., -1.].into_iter().enumerate() {
        let shift = vector![-sign * 0.15, 0., sign * (distance * 0.5 - 0.28)];
        for handle in duel.fighters[slot].bodies {
            let body = &mut duel.world.bodies[handle];
            body.set_translation(body.translation() + shift, true);
        }
    }
    for _ in 0..40 {
        duel.step();
    }
    duel
}

#[test]
fn a_held_headbutt_hits_once_in_reach_and_whiffs_out_of_reach() {
    for (distance, expected) in [(0.41, 1), (1.3, 0)] {
        let mut duel = facing_fighters(distance);
        let id = FighterId::First;
        duel.set_headbutt(id, true);
        let mut hits = Vec::new();
        for _ in 0..70 {
            duel.step();
            hits.extend_from_slice(duel.hits());
        }
        assert_eq!(hits.len(), expected, "distance {distance}: {hits:?}");
        for hit in hits {
            assert_eq!(hit.source, crate::StrikeSource::Headbutt);
            assert_eq!((hit.attacker, hit.defender), (id, FighterId::Second));
            assert!(hit.energy_j > 0. && hit.damage > 0.);
        }
        assert_eq!(duel.fighters[0].headbutt.attack_id, 1);
    }
}

#[test]
fn a_tap_drives_the_head_forward_and_spends_stamina_with_independent_hand_input() {
    let mut duel = facing_fighters(2.);
    let first = FighterId::First;
    let z = |d: &Duel| d.body_states(first)[BodyPart::Head.index()].state.position[2];
    let rest = z(&duel);
    duel.set_headbutt(first, true);
    duel.set_headbutt(first, false);
    duel.set_hand(first, Hand::Left, true);
    let mut forward: f32 = 0.;
    for tick in 0..32 {
        duel.step();
        if tick == 0 {
            assert!(duel.stamina(first) < 100.);
            assert_ne!(
                duel.hand_state(first, Hand::Left).attack_id,
                duel.fighters[0].headbutt.attack_id
            );
        }
        forward = forward.max(rest - z(&duel));
    }
    assert!(forward > 0.04, "head travel {forward}");
}

#[test]
fn a_wall_between_fighters_blocks_headbutt_damage() {
    let mut game = facing_fighters(0.41);
    game.world
        .colliders
        .insert(ColliderBuilder::cuboid(2., 2., 0.012).translation(vector![0., 1., 0.]));
    game.set_headbutt(FighterId::First, true);
    for _ in 0..50 {
        game.step();
        assert!(game.hits().is_empty());
    }
}

#[test]
fn cancellation_cooldown_stamina_and_countdown_gate_queued_attacks() {
    let first = FighterId::First;
    let mut game = facing_fighters(2.);
    game.set_headbutt(first, true);
    game.set_headbutt(first, false);
    game.clear_headbutt(first);
    game.step();
    assert_eq!(game.fighters[0].headbutt.attack_id, 0);
    game.fighters[0].walking.state.recovery_strength = 1.;
    game.set_headbutt(first, true);
    game.fighters[0].walking.state.recovery_strength = 0.;
    game.step();
    assert_eq!(game.fighters[0].headbutt.attack_id, 0);
    *game.grips.stamina_mut(first) = 1.;
    game.set_headbutt(first, true);
    game.step();
    assert_eq!(game.fighters[0].headbutt.attack_id, 0);
    *game.grips.stamina_mut(first) = 100.;
    game.set_headbutt(first, false);
    game.set_headbutt(first, true);
    game.step();
    game.clear_headbutt(first);
    for _ in 1..38 {
        game.set_headbutt(first, false);
        game.set_headbutt(first, true);
        game.step();
        assert_eq!(game.fighters[0].headbutt.attack_id, 1);
    }
    game.set_headbutt(first, false);
    game.set_headbutt(first, true);
    game.step();
    assert_eq!(game.fighters[0].headbutt.attack_id, 2);
    game.reset();
    assert_eq!(game.fighters[0].headbutt.attack_id, 0);
    let mut match_game = Duel::skyline_match(PhysicsConfig::default()).unwrap();
    match_game.set_headbutt(first, true);
    for _ in 0..181 {
        match_game.step();
    }
    assert_eq!(match_game.fighters[0].headbutt.attack_id, 0);
}

#[test]
fn only_a_tap_followed_by_a_hold_during_windup_charges_the_standing_headbutt() {
    let attack = |release: bool, second_press: Option<usize>| {
        let mut duel = facing_fighters(0.41);
        let id = FighterId::First;
        duel.set_headbutt(id, true);
        let mut start = None;
        let mut multiplier = 0.;
        let mut hits = Vec::new();
        for tick in 0..70 {
            if tick == 0 && release {
                duel.set_headbutt(id, false);
            }
            if second_press == Some(tick) {
                duel.set_headbutt(id, true);
            }
            duel.step();
            if let Some((_, scale)) = duel.fighters[0].headbutt.strike() {
                start.get_or_insert(tick + 1);
                multiplier = scale;
            }
            hits.extend_from_slice(duel.hits());
        }
        assert_eq!(
            hits.len(),
            1,
            "release {release}, second press {second_press:?}: {hits:?}"
        );
        assert_eq!(hits[0].source, crate::StrikeSource::Headbutt);
        (start.unwrap(), multiplier, hits[0].damage)
    };
    let tap = attack(true, None);
    assert_eq!(tap.0, 7);
    assert_eq!(attack(false, None), tap);
    assert_eq!(attack(true, Some(8)), tap);
    for press in [0, 2] {
        let charged = attack(true, Some(press));
        assert!(
            charged.0 > tap.0 && charged.1 > tap.1 && charged.2 > tap.2,
            "{charged:?} vs {tap:?}"
        );
    }
}

#[test]
fn cancelling_a_partly_charged_headbutt_does_not_launch_it() {
    let mut game = facing_fighters(0.41);
    let id = FighterId::First;
    game.set_headbutt(id, true);
    game.set_headbutt(id, false);
    game.step();
    game.set_headbutt(id, true);
    for _ in 0..10 {
        game.step();
        assert!(game.hits().is_empty());
    }
    game.clear_headbutt(id);
    for _ in 0..45 {
        game.step();
        assert!(game.fighters[0].headbutt.strike().is_none());
        assert!(game.hits().is_empty());
    }
    game.set_headbutt(id, true);
    game.set_headbutt(id, false);
    for _ in 0..7 {
        game.step();
    }
    assert_eq!(game.fighters[0].headbutt.strike(), Some((2, 1.)));
}

#[test]
fn a_running_jump_carries_a_held_headbutt_head_first_into_the_defender() {
    let id = FighterId::First;
    for (running, hold_jump, hold_head, expect_dive) in [
        (true, true, true, true),
        (false, true, true, false),
        (true, false, true, false),
        (true, true, false, false),
    ] {
        let mut game = facing_fighters(4.5);
        game.set_input(id, [0., -1.], running).unwrap();
        for _ in 0..40 {
            game.step();
        }
        game.set_jump(id, true);
        for _ in 0..3 {
            game.step();
        }
        if !hold_jump {
            game.set_jump(id, false);
        }
        game.set_headbutt(id, true);
        if !hold_head {
            game.set_headbutt(id, false);
        }
        let mut dive = false;
        let mut head_lead = 0.0_f32;
        let mut hits = Vec::new();
        for _ in 0..60 {
            game.step();
            let fighter = &game.fighters[0];
            if fighter.headbutt.diving() && fighter.headbutt.flop_heading().is_none() {
                dive = true;
                let bodies = game.body_states(id);
                head_lead = head_lead.max(
                    bodies[BodyPart::Pelvis.index()].state.position[2]
                        - bodies[BodyPart::Head.index()].state.position[2],
                );
            }
            hits.extend_from_slice(game.hits());
        }
        assert_eq!(dive, expect_dive);
        if dive {
            assert_eq!(game.vitals(id).health, 100.);
            assert!(head_lead > 0.25, "head led hips by {head_lead} m");
            assert_eq!(hits.len(), 1, "hits {hits:?}");
            assert_eq!(hits[0].source, crate::StrikeSource::Headbutt);
        }
    }
}

#[test]
fn a_midair_tap_then_hold_launches_one_head_first_strike_without_a_run_up() {
    let id = FighterId::First;
    let trial = |distance, second_press: Option<u32>, cancel: bool| {
        let mut game = facing_fighters(distance);
        game.set_jump(id, true);
        game.set_jump(id, false);
        for _ in 0..4 {
            game.step();
        }
        game.set_headbutt(id, true);
        if second_press.is_some() {
            game.set_headbutt(id, false);
        }
        let mut head_lead = 0.0_f32;
        let mut scale = 0.0_f32;
        let mut hits = Vec::new();
        for tick in 0..75 {
            if second_press == Some(tick) {
                game.set_headbutt(id, true);
            }
            if cancel && tick == 10 {
                game.clear_headbutt(id);
            }
            game.step();
            let attack = &game.fighters[0].headbutt;
            if attack.diving() {
                let bodies = game.body_states(id);
                head_lead = head_lead.max(
                    bodies[BodyPart::Pelvis.index()].state.position[2]
                        - bodies[BodyPart::Head.index()].state.position[2],
                );
            }
            if let Some((_, damage_scale)) = attack.strike() {
                scale = scale.max(damage_scale);
            }
            hits.extend_from_slice(game.hits());
        }
        if !hits.is_empty() {
            assert_eq!(
                game.vitals(id).health,
                100.,
                "a connected headbutt must not charge a miss on landing"
            );
        }
        (head_lead, scale, hits)
    };
    for second_press in [0, 2] {
        let (lead, scale, hits) = trial(0.65, Some(second_press), false);
        assert!(lead > 0.35 && scale > 1.55);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].source, crate::StrikeSource::Headbutt);
        assert_eq!(
            (hits[0].attacker, hits[0].defender),
            (id, FighterId::Second)
        );
    }
    let (lead, _, hits) = trial(1.3, Some(1), false);
    assert!(lead > 0.35 && hits.is_empty());
    for press in [None, Some(9)] {
        let (lead, scale, _) = trial(0.65, press, false);
        assert_eq!((lead, scale), (0., 1.));
    }
    let (lead, scale, hits) = trial(0.65, Some(1), true);
    assert_eq!((lead, scale), (0., 0.));
    assert!(hits.is_empty());
}

#[test]
fn a_belly_flop_shoves_on_torso_contact_and_scores_one_light_hit() {
    let trial = |distance, use_knockback: bool, head_first| {
        let mut game = facing_fighters(distance);
        if !use_knockback {
            game.combat.reactions.belly_flop_knockback_n_s = 0.;
        }
        let attacker = FighterId::First;
        if head_first {
            game.set_headbutt(attacker, true);
            game.set_jump(attacker, true);
        } else {
            game.set_jump(attacker, true);
            game.set_headbutt(attacker, true);
        }
        let mut tucked_forward = false;
        let mut hits = Vec::new();
        let mut outward_speed = 0.;
        for _ in 0..90 {
            game.step();
            if game.fighters[0].headbutt.flop_heading().is_some() {
                let bodies = game.body_states(attacker);
                tucked_forward |= bodies[BodyPart::Pelvis.index()].state.position[2]
                    - bodies[BodyPart::Head.index()].state.position[2]
                    > 0.35;
            }
            if !game.hits().is_empty() {
                let bodies = game.body_states(FighterId::Second);
                let mass: f32 = bodies.iter().map(|b| b.state.mass).sum();
                outward_speed = -bodies
                    .iter()
                    .map(|b| b.state.linear_velocity[2] * b.state.mass)
                    .sum::<f32>()
                    / mass;
                hits.extend_from_slice(game.hits());
            }
        }
        assert!(tucked_forward);
        assert_eq!(game.vitals(attacker).health, 100.);
        (hits, outward_speed)
    };
    for head_first in [true, false] {
        let (hits, speed) = trial(0.7, true, head_first);
        assert_eq!(hits.len(), 1);
        let hit = hits[0];
        assert_eq!(hit.source, crate::StrikeSource::BellyFlop);
        assert!(hit.damage > 0. && hit.damage < 10. && hit.direction[2] < -0.95);
        let (_, unassisted) = trial(0.7, false, head_first);
        assert!(
            speed - unassisted > 0.8,
            "outward speed gain {}",
            speed - unassisted
        );
    }
    assert!(trial(3., true, false).0.is_empty());
}

#[test]
fn a_missed_diving_headbutt_can_concuss_the_attacker_on_a_head_first_landing() {
    let id = FighterId::First;
    // The earlier running dive lands on other limbs. The later pitch and the
    // charged dive drive the head into the same flat floor.
    for (running, delay, head_first) in [(true, 4, false), (true, 16, true), (false, 4, true)] {
        let mut game = facing_fighters(8.);
        if running {
            game.set_input(id, [0., -1.], true).unwrap();
            for _ in 0..40 {
                game.step();
            }
        }
        game.set_jump(id, true);
        if !running {
            game.set_jump(id, false);
        }
        for _ in 0..delay {
            game.step();
        }
        game.set_headbutt(id, true);
        if !running {
            game.set_headbutt(id, false);
            game.step();
            game.set_headbutt(id, true);
        }
        let mut dived = false;
        for _ in 0..100 {
            game.step();
            dived |= game.fighters[0].headbutt.diving();
            assert!(game.hits().is_empty());
        }
        assert!(dived);
        assert_eq!(game.vitals(FighterId::Second).health, 100.);
        assert_eq!(game.vitals(id).knockouts, u32::from(head_first));
        if head_first {
            assert_eq!(game.vitals(id).phase, crate::Consciousness::KnockedOut);
            for _ in 0..240 {
                game.step();
            }
            assert_eq!(game.vitals(id).phase, crate::Consciousness::Active);
            assert_eq!(game.vitals(id).knockouts, 1);
        } else {
            assert_eq!(game.vitals(id).health, 100.);
        }
    }
}
