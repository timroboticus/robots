//! Needs the humanoid's body: `python -m robots_gym.get humanoid`.

use bevy::prelude::*;
use engine::prelude::*;
use humanoid::arenas::{EXAM_SEEDS, exam};
use humanoid::conductor::CONDUCTOR;
use humanoid::humanoid;
use robots_gym::{Brain, Legs, Orders};

fn env(name: &str, default: f32) -> f32 {
    std::env::var(name).map_or(default, |v| v.parse().unwrap())
}

#[test]
fn a_script_picks_a_block_from_a_table() {
    let humanoid = match humanoid() {
        Ok(humanoid) => humanoid,
        Err(error) => return eprintln!("skipped: {error}"),
    };
    let half = Vec3::new(env("HALF", 0.025), 0.04, 0.025);
    let mut app = headless_app(1);
    app.finish();
    app.cleanup();
    let floor = ArenaConfig {
        obstacle_count: 0,
        ..default()
    }
    .with_materials(&parts::catalog(), "concrete", "plywood")
    .unwrap();
    let wood = floor.obstacle_material.clone().unwrap();
    let world = app.world_mut();
    let mut commands = world.commands();
    ArenaLayout::generate(0, &floor)
        .unwrap()
        .spawn(&mut commands, &floor);
    let robot = humanoid.legged.spawn(&mut commands, Transform::IDENTITY);
    world.flush();

    let trace = std::env::var("TRACE").is_ok();
    let hand = |world: &World| {
        let brain = world.get::<Brain>(robot).unwrap();
        brain.hands().unwrap().places(world, robot).unwrap()[0]
    };
    let step = |app: &mut App, orders: &Orders| {
        let world = app.world_mut();
        let command = world
            .get::<Brain>(robot)
            .unwrap()
            .orders(&Legs::Walk, orders);
        world
            .get_mut::<Circuit>(robot)
            .unwrap()
            .send_command(command);
        app.update();
    };
    let arms = |world: &World, pitch: f32, elbow: f32| {
        let hands = world.get::<Brain>(robot).unwrap().hands().unwrap();
        let mut arms = hands.arm_start_rad.clone();
        (arms[0], arms[3], arms[4]) = (pitch, elbow, env("ROLL", -0.26));
        Some(arms)
    };
    let open = 2.0 * half.x + 0.05;
    let (pitch, elbow) = (env("SP", 0.0), env("EL", 1.4));
    // The forearm ahead, the jaw open.
    for i in 0..3 * TIMESTEP_HZ as usize {
        let orders = Orders {
            grippers_m: [open, 0.0],
            arms_rad: arms(app.world(), pitch, elbow),
            ..default()
        };
        step(&mut app, &orders);
        if trace && i % 30 == 29 {
            let world = app.world();
            let trunk = world.get::<Transform>(robot).unwrap();
            eprintln!(
                "hold  trunk {:.3?} up {:.2} hand {:.3?}",
                trunk.translation,
                trunk.up().y,
                hand(world)
            );
        }
    }
    // A table with a block on it where the hand will be when it has walked 0.3 m.
    let at = hand(app.world());
    let top = at.y - half.y + env("LOW", 0.0);
    let table = Vec3::new(0.8, top, 0.5);
    let ahead = 0.3;
    let place = Vec3::new(at.x + env("OFF", 0.03), top + half.y + 0.002, at.z - ahead);
    let world = app.world_mut();
    let mut commands = world.commands();
    commands.spawn((
        StaticGeom(GeomDef::new("table", Shape::Box(table), 0.0, wood.clone())),
        Transform::from_xyz(place.x, top / 2.0, place.z + 0.06 - table.z / 2.0),
    ));
    let mut block = BodyDef::new("block", JointDef::Free).at(Transform::from_translation(place));
    block
        .geoms
        .push(GeomDef::new("block", Shape::Box(2.0 * half), 0.15, wood));
    let block = commands.spawn(BodyTree(block)).id();
    world.flush();
    app.update();

    let mut phase = 0;
    let mut since = 0;
    for i in 0..30 * TIMESTEP_HZ as usize {
        let world = app.world();
        let trunk = *world.get::<Transform>(robot).unwrap();
        let thing = world.get::<Transform>(block).unwrap().translation;
        let off = thing - hand(world);
        let (to_go, aside) = (-off.z, off.x);
        let mut orders = Orders {
            grippers_m: [open, 0.0],
            arms_rad: arms(world, pitch, elbow),
            ..default()
        };
        let facing = trunk.rotation * Vec3::NEG_Z;
        let turn_right = 1.5 * f32::atan2(-facing.x, -facing.z);
        match phase {
            // Up to the block, the hand kept in line with it.
            0 => {
                orders.speeds = [
                    (1.5 * to_go).clamp(0.0, 0.2),
                    turn_right.clamp(-0.3, 0.3),
                    (2.0 * aside).clamp(-0.15, 0.15),
                ];
                if to_go < 0.005 {
                    (phase, since) = (1, i);
                }
            }
            1 => {
                orders.grippers_m[0] = -0.01;
                if i - since > TIMESTEP_HZ as usize {
                    (phase, since) = (2, i);
                }
            }
            2 => {
                orders.grippers_m[0] = -0.01;
                orders.arms_rad = arms(world, pitch - 0.35, 1.57);
                if i - since > TIMESTEP_HZ as usize {
                    (phase, since) = (3, i);
                }
            }
            _ => {
                orders.grippers_m[0] = -0.01;
                orders.arms_rad = arms(world, pitch - 0.35, 1.57);
                orders.speeds = [-0.2, 0.0, 0.0];
                if i - since > 3 * TIMESTEP_HZ as usize {
                    break;
                }
            }
        }
        if trace && i % 30 == 0 {
            eprintln!(
                "phase {phase} trunk {:.3?} up {:.2} hand {:.3?} block {:.3?} to go {to_go:.3} aside {aside:.3}",
                trunk.translation,
                trunk.up().y,
                hand(world),
                thing
            );
        }
        step(&mut app, &orders);
    }
    let world = app.world();
    let thing = world.get::<Transform>(block).unwrap().translation;
    let trunk = world.get::<Transform>(robot).unwrap();
    eprintln!(
        "phase {phase} block {thing:.3?} rose {:.3} trunk {:.3?} up {:.2}",
        thing.y - place.y,
        trunk.translation,
        trunk.up().y
    );
    assert!(
        phase == 3 && thing.y - place.y > 0.03 && thing.z > place.z + 0.3 && trunk.up().y > 0.9
    );
}

fn carries(arena: &str, network: &str) {
    if let Err(error) = humanoid() {
        return eprintln!("skipped: {error}");
    }
    let seeds: Vec<u64> = std::env::var("SEEDS").map_or(vec![0, 2], |s| {
        s.split(',').map(|s| s.parse().unwrap()).collect()
    });
    let tries: Vec<exam::Try> = seeds
        .iter()
        .map(|seed| exam::Try {
            arena: std::env::var("ARENA").unwrap_or(arena.into()),
            level: env("LEVEL", 0.5),
            seed: EXAM_SEEDS + seed,
            network: std::env::var("NETWORK").unwrap_or(network.into()),
        })
        .collect();
    let records = exam::exam(&tries, "networks".as_ref(), 0.6, default(), 4).unwrap();
    let passed = records.iter().filter(|r| r.passed).count();
    assert_eq!(passed, tries.len());
}

#[test]
fn it_carries_a_parcel_through_the_warehouse() {
    carries("warehouse", "walk");
}

#[test]
fn it_carries_a_parcel_from_one_station_to_another() {
    carries("pickup+corridor+dropoff", "walk");
}

#[test]
fn the_conductor_carries_a_parcel_and_goes_on() {
    carries("warehouse+sprint", CONDUCTOR);
}
