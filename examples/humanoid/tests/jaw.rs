//! Needs the humanoid's body: `python -m robots_gym.get humanoid`.

use bevy::prelude::*;
use engine::prelude::*;
use humanoid::humanoid;
use robots_gym::{Brain, Legs, Orders};

fn env(name: &str, default: f32) -> f32 {
    std::env::var(name).map_or(default, |v| v.parse().unwrap())
}

#[test]
#[ignore = "fails: after one hard press on a block the jaw is 0.22 rad from what its servo reads, and stays there"]
fn the_jaw_comes_back_after_a_press() {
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

    // How far the jaw is turned against the palm, as the servo reads it and as the bodies are.
    let measure = |app: &App| {
        let world = app.world();
        let bodies = &world.get::<TreeBodies>(robot).unwrap().0;
        let pose = |name: &str| *world.get::<Transform>(bodies[name]).unwrap();
        let (palm, jaw) = (pose("hand_left_palm"), pose("hand_left_jaw"));
        let (axis, angle) = (palm.rotation.inverse() * jaw.rotation).to_axis_angle();
        let hands = world.get::<Brain>(robot).unwrap().hands().unwrap();
        let circuit = world.get::<Circuit>(robot).unwrap();
        (
            hands.gripper_joints(circuit).unwrap()[0].angle_rad,
            -axis.x * angle,
        )
    };
    let orders = |app: &App, width: f32, speeds: [f32; 3]| Orders {
        speeds,
        grippers_m: [width, 0.0],
        arms_rad: arms(app.world(), pitch, elbow),
        ..default()
    };
    // Up to the block with the jaw open.
    for _ in 0..10 * TIMESTEP_HZ as usize {
        let world = app.world();
        let off = world.get::<Transform>(block).unwrap().translation - hand(world);
        if -off.z < 0.03 {
            break;
        }
        let ahead = (-1.5 * off.z).clamp(0.12, 0.2);
        let o = orders(&app, 0.2, [ahead, 0.0, (2.0 * off.x).clamp(-0.15, 0.15)]);
        step(&mut app, &o);
    }
    let (read, is) = measure(&app);
    eprintln!("open, before the press: the servo reads {read:.3} rad, the jaw is at {is:.3}");
    assert!((read - is).abs() < 0.01);
    let mut worst: f32 = 0.0;
    for cycle in 0..3 {
        for (what, width, seconds) in [("pressed", -0.01, 3.0), ("open", 0.2, 2.0)] {
            for _ in 0..(seconds * TIMESTEP_HZ as f32) as usize {
                let o = orders(&app, width, [0.0; 3]);
                step(&mut app, &o);
            }
            let (read, is) = measure(&app);
            eprintln!("{what} {cycle}: the servo reads {read:.3} rad, the jaw is at {is:.3}");
            if what == "open" {
                worst = worst.max((read - is).abs());
            }
        }
    }
    // 2 mm at the pads, which are about 7 cm from the joint.
    assert!(
        worst < 0.03,
        "open again, the jaw is {worst:.3} rad from what its servo reads"
    );
}
