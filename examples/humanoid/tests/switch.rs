//! Needs the humanoid's body: `python -m robots_gym.get humanoid`.

use bevy::prelude::*;
use engine::prelude::*;
use humanoid::{Course, Lane, Networks, begin, follow, humanoid};
use robots_gym::{Brain, Mode, Orders, robots};

#[test]
fn it_goes_on_with_another_network() {
    let humanoid = match humanoid() {
        Ok(humanoid) => humanoid,
        Err(error) => return eprintln!("skipped: {error}"),
    };
    let mut app = headless_app(5);
    let mut networks = Networks::find("networks".as_ref());
    networks.pick("walk");
    app.insert_resource(networks)
        .insert_resource(humanoid)
        .insert_resource(Course {
            seed: 5,
            level: 0.5,
            stations: Some(vec!["sprint".into()]),
        });
    app.finish();
    app.cleanup();
    let robot = begin(app.world_mut()).unwrap();

    let mut go = |name: &str, seconds: usize| {
        let world = app.world_mut();
        let mut networks = world.resource_mut::<Networks>();
        networks.pick(name);
        let legs = networks.legs().clone();
        let brain = world.get::<Brain>(robot).unwrap();
        brain.choose(&legs).unwrap();
        for _ in 0..seconds * TIMESTEP_HZ as usize {
            let world = app.world_mut();
            let at = *world.get::<Transform>(robot).unwrap();
            let speeds = follow(&world.resource::<Lane>().0, &at, 0.5);
            let orders = Orders {
                speeds,
                ..default()
            };
            let command = world.get::<Brain>(robot).unwrap().orders(&legs, &orders);
            world
                .get_mut::<Circuit>(robot)
                .unwrap()
                .send_command(command);
            app.update();
        }
        let world = app.world();
        let at = world.get::<Transform>(robot).unwrap().translation;
        let along = world.resource::<Lane>().0.along_aside(at.xz()).0;
        (along, world.get::<Brain>(robot).unwrap().mode())
    };

    let (first, mode) = go("walk", 4);
    assert!(first > 0.8 && mode == Mode::Walking, "{first} {mode:?}");
    let (second, mode) = go("agility", 3);
    assert!(
        second > first + 0.8 && mode == Mode::Climbing,
        "{second} {mode:?}"
    );
    let file = robots().join("humanoid/stairs.bin");
    let (third, mode) = go(file.to_str().unwrap(), 1);
    assert!(third > second && mode == Mode::Climbing, "{third} {mode:?}");
    let (last, mode) = go("walk", 3);
    assert!(
        last > third + 0.5 && mode == Mode::Walking,
        "{last} {mode:?}"
    );
}
