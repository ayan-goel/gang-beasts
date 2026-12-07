use super::*;
use crate::{Hand, HandPhase, PhysicsConfig};

#[test]
fn a_physical_hit_disables_motor_drive_and_actions_until_the_wake_ramp_finishes() {
    let mut d = Duel::new(PhysicsConfig::default()).unwrap();
    let victim = FighterId::Second;
    for _ in 0..60 {
        d.step();
    }
    // Set health directly: one 99.9-point hit would now be a knockdown of its own.
    d.vitals[victim as usize].health = 0.1;
    d.set_hand(FighterId::First, Hand::Left, true);
    for _ in 0..24 {
        d.step();
        if d.vitals(victim).phase == Consciousness::KnockedOut {
            break;
        }
    }
    assert_eq!(
        d.consciousness_changes(),
        &[(victim, Consciousness::KnockedOut)]
    );
    let since = d.tick();
    let joints = d.fighters[1]
        .parts(&d.definition, &d.physics, d.tick)
        .joints;
    d.set_input(victim, [1., 0.], true).unwrap();
    d.set_lift(victim, true);
    d.set_headbutt(victim, true);
    d.set_jump(victim, true);
    d.set_hand(victim, Hand::Right, true);
    // The three downed inputs share a single recovery credit.
    let down =
        u64::from(d.health_rules.first_ko_ticks) - u64::from(d.health_rules.mash_reduction_ticks);
    let cap = |d: &Duel| {
        joints
            .iter()
            .flat_map(|&h| d.world.impulse_joints.get(h).unwrap().data.motors)
            .filter(|m| m.stiffness != 0. || m.damping != 0.)
            .map(|m| m.max_force)
            .fold(0., f32::max)
    };
    // A knocked-out body keeps only a small crumple share of its motor torque.
    let crumple = d.presets.tone.knockout_effort * 150. + 1e-3;
    for _ in 0..down {
        d.step();
        assert_eq!(d.hand_state(victim, Hand::Right).phase, HandPhase::Idle);
        assert!(cap(&d) <= crumple, "knocked-out torque {}", cap(&d));
    }
    assert_eq!(
        d.consciousness_changes(),
        &[(victim, Consciousness::Recovering)]
    );
    d.step();
    let first = cap(&d);
    assert!(first > 0.);
    for _ in 1..30 {
        d.step();
    }
    assert!(cap(&d) > first * 4.);
    assert_eq!(d.tick(), since + down + 30);
    assert_eq!(
        d.consciousness_changes(),
        &[(victim, Consciousness::Active)]
    );
    assert!(!d.lifting[1]);
    assert_eq!(d.fighters[1].headbutt.attack_id, 0);
    assert_eq!(d.hand_state(victim, Hand::Right).phase, HandPhase::Idle);
    d.set_hand(victim, Hand::Right, true);
    d.step();
    assert_eq!(d.hand_state(victim, Hand::Right).phase, HandPhase::WindUp);
}

#[test]
fn losing_consciousness_releases_only_outgoing_grips_without_changing_body_state() {
    let mut d = Duel::new(PhysicsConfig::default()).unwrap();
    d.set_input(FighterId::Second, [0., 1.], false).unwrap();
    for id in [FighterId::First, FighterId::Second] {
        d.set_hand(id, Hand::Left, true);
    }
    for _ in 0..25 {
        d.step();
    }
    for id in [FighterId::First, FighterId::Second] {
        assert!(d.grip(id, Hand::Left).is_some());
    }
    let victim = FighterId::Second;
    let before = d.body_states(victim);
    // Inject a completed hit at the resolver boundary to isolate grip ownership from punch geometry.
    d.hits = vec![crate::StrikeHit {
        tick: d.tick,
        attacker: FighterId::First,
        defender: victim,
        source: crate::StrikeSource::Punch(Hand::Right),
        attack_id: 2,
        region: crate::BodyPart::Chest,
        closing_speed: 3.,
        energy_j: 5.,
        damage: 30.,
        direction: [0., 0., -1.],
        force_scale: 1.,
    }];
    // Set the remaining health directly: incidental punches while the two walk
    // together now land reliably, so their damage is not a fixed quantity.
    d.vitals[1].health = 30.;
    d.resolve_health([0.; FighterId::ALL.len()]);
    assert_eq!(d.vitals(victim).phase, Consciousness::KnockedOut);
    assert!(d.grip(victim, Hand::Left).is_none());
    assert!(d.grip(FighterId::First, Hand::Left).is_some());
    assert_eq!(before, d.body_states(victim));
    d.reset();
    assert_eq!(d.vitals(victim).knockouts, 0);
    assert!(d.consciousness_changes().is_empty());
}

#[test]
fn simultaneous_real_punches_can_knock_out_both_fighters_on_the_same_tick() {
    let mut d = Duel::new(PhysicsConfig::default()).unwrap();
    for _ in 0..60 {
        d.step();
    }
    for id in [FighterId::First, FighterId::Second] {
        d.vitals[id as usize].health = 1.;
        d.set_hand(id, Hand::Left, true);
        d.set_hand(id, Hand::Left, false);
    }
    for _ in 0..24 {
        d.step();
        if !d.consciousness_changes().is_empty() {
            break;
        }
    }
    assert_eq!(d.hits().len(), 2);
    assert_eq!(
        d.consciousness_changes(),
        &[
            (FighterId::First, Consciousness::KnockedOut),
            (FighterId::Second, Consciousness::KnockedOut)
        ]
    );
    d.step();
    assert!(d.consciousness_changes().is_empty());
}

#[test]
fn waking_counts_new_edges_across_buttons_once_per_half_second() {
    let victim = FighterId::Second;
    let duration = |mash: bool| {
        let mut game = Duel::new(PhysicsConfig::default()).unwrap();
        game.set_jump(victim, true);
        let i = victim as usize;
        game.vitals[i].advance(0, 100., &game.health_rules);
        for t in 1..=180 {
            // A jump already held when the knockout began must not earn credit.
            game.set_jump(victim, true);
            if mash {
                for hand in [Hand::Left, Hand::Right] {
                    game.set_hand(victim, hand, true);
                    game.set_hand(victim, hand, false);
                }
                game.set_kick(victim, true);
                game.set_kick(victim, false);
                game.set_headbutt(victim, true);
                game.set_headbutt(victim, false);
            }
            game.step();
            assert!(game.hits().is_empty());
            if t == 1 || t == 30 {
                assert_eq!(game.vitals(victim).health, if mash { 5. } else { 0. });
            }
            if t == 31 {
                assert_eq!(game.vitals(victim).health, if mash { 10. } else { 0. });
            }
            if game.vitals(victim).phase == Consciousness::Recovering {
                assert_eq!(game.vitals(victim).health, 100.);
                return t;
            }
        }
        panic!("fighter never woke");
    };
    assert_eq!(duration(false), 180);
    assert_eq!(duration(true), 162);
}

#[test]
fn focus_loss_cancels_unsampled_recovery_presses() {
    let mut game = Duel::new(PhysicsConfig::default()).unwrap();
    let id = FighterId::First;
    game.vitals[0].advance(0, 100., &game.health_rules);
    game.set_kick(id, true);
    game.clear_kick(id);
    game.set_jump(id, true);
    game.clear_jump(id);
    game.set_hand(id, Hand::Left, true);
    game.clear_hands(id);
    game.set_headbutt(id, true);
    game.clear_headbutt(id);
    game.step();
    assert_eq!(game.vitals(id).health, 0.);
}

#[test]
fn hard_floor_landings_cost_health_once_and_a_worn_fighter_can_be_knocked_out() {
    use rapier3d::prelude::*;
    let drop_onto_deck = |relative_speed: f32, deck_velocity: f32, health: f32| {
        let mut game = super::super::punch_drive_tests::facing(3., 0.);
        let id = FighterId::First;
        let floor = game
            .world
            .colliders
            .iter()
            .find(|(_, c)| c.parent().is_none())
            .unwrap()
            .0;
        let pose = *game.world.colliders[floor].position();
        let deck = game.world.bodies.insert(
            RigidBodyBuilder::kinematic_velocity_based().linvel(Vector::y() * deck_velocity),
        );
        game.world
            .colliders
            .set_parent(floor, Some(deck), &mut game.world.bodies);
        game.world.colliders[floor].set_position_wrt_parent(pose);
        for handle in game.fighters[0].bodies {
            let body = &mut game.world.bodies[handle];
            body.set_translation(*body.translation() + Vector::y() * 0.35, true);
            body.set_linvel(Vector::y() * (deck_velocity - relative_speed), true);
        }
        game.vitals[0].health = health;
        let mut losses = 0;
        let mut previous = health;
        for _ in 0..35 {
            game.step();
            assert!(game.hits().is_empty());
            let current = game.vitals(id).health;
            if current < previous {
                losses += 1;
            }
            previous = current;
        }
        (previous, losses, game.vitals(id).phase)
    };
    let safe = drop_onto_deck(1., -6., 100.);
    assert_eq!(safe, (100., 0, Consciousness::Active));
    let (health, losses, phase) = drop_onto_deck(8., 0., 100.);
    assert!((50.0..95.0).contains(&health), "remaining health {health}");
    assert_eq!((losses, phase), (1, Consciousness::Active));
    for deck_velocity in [-3., 8.] {
        let moving = drop_onto_deck(8., deck_velocity, 100.);
        assert!((health - moving.0).abs() < 1., "{health} vs {moving:?}");
    }
    assert_eq!(drop_onto_deck(8., 0., 3.).2, Consciousness::KnockedOut);
}
