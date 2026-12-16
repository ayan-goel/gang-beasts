//! Native acceptance for the beast controller on flat ground.

use super::*;
use crate::{PhysicsConfig, TICK_SECONDS};

pub(crate) struct Lab {
    pub world: PhysicsWorld,
    pub beasts: Vec<Beast>,
    pub tuning: BeastTuning,
}

impl Lab {
    pub fn new(spawns: &[([f32; 3], f32)]) -> Self {
        let physics =
            PhysicsConfig::from_json(include_str!("../../../../config/physics.json")).unwrap();
        let mut world = PhysicsWorld::new(&physics);
        world.colliders.insert(
            ColliderBuilder::cuboid(30.0, 0.5, 30.0)
                .translation(vector![0.0, -0.5, 0.0])
                .friction(0.9)
                .collision_groups(crate::arena::stage_groups()),
        );
        let tuning = BeastTuning::bundled().unwrap();
        let beasts = spawns
            .iter()
            .enumerate()
            .map(|(i, (at, yaw))| Beast::spawn(&mut world, i, *at, *yaw, &tuning))
            .collect();
        Self {
            world,
            beasts,
            tuning,
        }
    }

    pub fn step(&mut self) {
        for b in &mut self.beasts {
            b.control(&mut self.world, &self.tuning, TICK_SECONDS);
        }
        self.world.step();
    }

    pub fn run(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.step();
        }
    }

    pub fn pelvis(&self, i: usize) -> Point<Real> {
        self.beasts[i].position(&self.world, BodyPart::Pelvis)
    }

    pub fn shove(&mut self, i: usize, part: BodyPart, impulse: Vector<Real>) {
        let h = self.beasts[i].part(part);
        self.world.bodies[h].apply_impulse(impulse, true);
    }
}

fn solo() -> Lab {
    Lab::new(&[([0.0, 0.0, 0.0], 0.0)])
}

#[test]
fn stands_still_for_twenty_seconds() {
    let mut lab = solo();
    let mut worst = 0.0f32;
    for _ in 0..1200 {
        lab.step();
        worst = worst.max(lab.beasts[0].tilt(&lab.world));
    }
    let p = lab.pelvis(0);
    println!("pelvis {p:?} worst tilt {:.1} deg", worst.to_degrees());
    assert_eq!(lab.beasts[0].stance, Stance::Standing);
    assert!(
        worst.to_degrees() < 8.0,
        "standing wobble {:.1} deg",
        worst.to_degrees()
    );
    assert!((p.y - 0.58).abs() < 0.06, "pelvis height {}", p.y);
    assert!(p.x.abs() < 0.1 && p.z.abs() < 0.1, "drifted to {p:?}");
}

#[test]
fn walks_and_runs_at_target_speed_without_falling() {
    let mut lab = solo();
    lab.run(30);
    lab.beasts[0].set_input(BeastInput {
        direction: [0.0, -1.0],
        ..Default::default()
    });
    lab.run(60);
    let start = lab.pelvis(0);
    lab.run(120);
    let walked = (lab.pelvis(0) - start).norm() / 2.0;
    lab.beasts[0].set_input(BeastInput {
        direction: [0.0, -1.0],
        run: true,
        ..Default::default()
    });
    lab.run(60);
    let start = lab.pelvis(0);
    lab.run(120);
    let ran = (lab.pelvis(0) - start).norm() / 2.0;
    println!(
        "walk {walked:.2} m/s run {ran:.2} m/s tilt {:.1}",
        lab.beasts[0].tilt(&lab.world).to_degrees()
    );
    assert_eq!(lab.beasts[0].stance, Stance::Standing);
    assert!(
        (walked - lab.tuning.movement.walk_m_s).abs() < 0.3,
        "walk {walked}"
    );
    assert!((ran - lab.tuning.movement.run_m_s).abs() < 0.4, "run {ran}");
}

#[test]
fn turns_circles_and_stops_upright() {
    let mut lab = solo();
    for t in 0..600 {
        let a = t as f32 * 0.02;
        lab.beasts[0].set_input(BeastInput {
            direction: [a.cos(), a.sin()],
            run: t % 200 > 100,
            ..Default::default()
        });
        lab.step();
        assert!(lab.beasts[0].is_upright(), "fell at tick {t}");
    }
    // Reversals: snap from full left to full right repeatedly.
    for t in 0..300 {
        let dir = if (t / 40) % 2 == 0 { 1.0 } else { -1.0 };
        lab.beasts[0].set_input(BeastInput {
            direction: [dir, 0.0],
            run: true,
            ..Default::default()
        });
        lab.step();
        assert!(lab.beasts[0].is_upright(), "fell reversing at tick {t}");
    }
    lab.beasts[0].set_input(BeastInput::default());
    lab.run(90);
    let v = lab.beasts[0].velocity(&lab.world);
    assert!(vector![v.x, v.z].norm() < 0.15, "still sliding at {v:?}");
    let forward = lab.beasts[0].forward();
    assert!(forward.x < -0.9, "faces last input, got {forward:?}");
}

#[test]
fn jumps_and_lands_on_its_feet() {
    let mut lab = solo();
    lab.run(30);
    let base = lab.pelvis(0).y;
    lab.beasts[0].set_input(BeastInput {
        jump: true,
        ..Default::default()
    });
    let mut peak = base;
    let mut left_ground = false;
    for _ in 0..90 {
        lab.step();
        peak = peak.max(lab.pelvis(0).y);
        left_ground |= lab.beasts[0].stance == Stance::Airborne;
    }
    lab.beasts[0].set_input(BeastInput::default());
    lab.run(60);
    println!("jump height {:.2}", peak - base);
    assert!(left_ground);
    assert!(
        (0.35..0.8).contains(&(peak - base)),
        "jump height {}",
        peak - base
    );
    assert_eq!(lab.beasts[0].stance, Stance::Standing);
}

#[test]
fn holding_jump_does_not_bunny_hop() {
    let mut lab = solo();
    lab.run(30);
    lab.beasts[0].set_input(BeastInput {
        jump: true,
        ..Default::default()
    });
    let mut launches = 0;
    let mut was_air = false;
    for _ in 0..240 {
        lab.step();
        let air = lab.beasts[0].stance == Stance::Airborne;
        if air && !was_air {
            launches += 1;
        }
        was_air = air;
    }
    assert_eq!(launches, 1);
}

#[test]
fn light_shove_staggers_but_does_not_topple() {
    let mut lab = solo();
    lab.run(30);
    lab.shove(0, BodyPart::Chest, vector![0.0, 0.0, 45.0]);
    let mut worst = 0.0f32;
    for _ in 0..180 {
        lab.step();
        worst = worst.max(lab.beasts[0].tilt(&lab.world));
        assert!(
            lab.beasts[0].is_upright(),
            "a 45 N s shove toppled the beast"
        );
    }
    println!("light shove worst tilt {:.1}", worst.to_degrees());
    assert!(
        worst.to_degrees() > 3.0,
        "a shove should visibly rock the beast"
    );
}

#[test]
fn heavy_shove_topples_then_beast_gets_up() {
    let mut lab = solo();
    lab.run(30);
    lab.shove(0, BodyPart::Head, vector![0.0, 0.0, 110.0]);
    let mut fell_at = None;
    let mut stood_at = None;
    for t in 0..600 {
        lab.step();
        if fell_at.is_none() && lab.beasts[0].stance == Stance::Down {
            fell_at = Some(t);
        }
        if fell_at.is_some() && lab.beasts[0].stance == Stance::Standing {
            stood_at = Some(t);
            break;
        }
    }
    println!("fell at {fell_at:?} stood at {stood_at:?}");
    assert!(fell_at.is_some(), "heavy shove should topple");
    let stood = stood_at.expect("beast should get back up");
    lab.run(120);
    assert_eq!(lab.beasts[0].stance, Stance::Standing);
    assert!(
        stood - fell_at.unwrap() < 240,
        "getting up took {} ticks",
        stood - fell_at.unwrap()
    );
}

#[test]
fn limp_beast_stays_down_until_revived() {
    let mut lab = solo();
    lab.run(30);
    let w = &mut lab.world;
    lab.beasts[0].go_limp(w);
    lab.run(240);
    assert!(
        lab.pelvis(0).y < 0.35,
        "limp body should collapse, pelvis {}",
        lab.pelvis(0).y
    );
    assert_eq!(lab.beasts[0].stance, Stance::Limp);
    lab.beasts[0].revive(&mut lab.world);
    lab.run(240);
    assert_eq!(lab.beasts[0].stance, Stance::Standing);
}

#[test]
fn a_trigger_cannot_support_a_walking_or_recovering_fighter() {
    let mut lab = solo();
    let floor = lab
        .world
        .colliders
        .iter()
        .find(|(_, c)| c.parent().is_none())
        .unwrap()
        .0;
    lab.world.colliders[floor].set_sensor(true);
    lab.step();
    assert!(lab.beasts[0].probe(&lab.world, &lab.tuning).is_none());
    lab.beasts[0].go_limp(&mut lab.world);
    lab.beasts[0].revive(&mut lab.world);
    lab.run(60);
    assert_eq!(lab.beasts[0].stance, Stance::Rising);
    assert!(lab.pelvis(0).y < -2.0);
}

#[test]
fn skyline_uses_the_same_leg_filter_as_the_training_floor() {
    let mut lab = solo();
    let arena = crate::arena::Skyline::insert(&mut lab.world).unwrap();
    let legs = rig::leg_groups(0, true);
    let down = rig::leg_groups(0, false);
    for (handle, collider) in lab.world.colliders.iter() {
        if handle == arena.fall_sensor || collider.parent().is_none() {
            continue;
        }
        let rb = &lab.world.bodies[collider.parent().unwrap()];
        if rb.is_fixed() {
            assert!(
                !legs.test(collider.collision_groups()),
                "upright leg catches stage {handle:?}"
            );
            assert!(down.test(collider.collision_groups()));
        }
    }
}

#[test]
fn an_idle_rider_stays_above_the_same_part_of_a_moving_deck() {
    let mut lab = solo();
    let floor = lab
        .world
        .colliders
        .iter()
        .find(|(_, c)| c.parent().is_none())
        .unwrap()
        .0;
    lab.world.remove_collider(floor);
    let deck = lab
        .world
        .bodies
        .insert(RigidBodyBuilder::kinematic_velocity_based().translation(vector![0., -0.1, 0.]));
    lab.world.colliders.insert_with_parent(
        ColliderBuilder::cuboid(4., 0.1, 3.).collision_groups(crate::arena::stage_groups()),
        deck,
        &mut lab.world.bodies,
    );
    lab.run(45);
    // Ramp up to avoid making the test depend on static friction at a sudden start.
    for t in 0..300 {
        lab.world.bodies[deck].set_linvel(vector![(t as f32 / 60.).min(1.), 0., 0.], true);
        lab.step();
        assert_eq!(lab.beasts[0].stance, Stance::Standing);
    }
    let slip = lab.pelvis(0).x - lab.world.bodies[deck].translation().x;
    assert!(slip.abs() < 0.2, "slid {slip} m relative to the deck");
}
