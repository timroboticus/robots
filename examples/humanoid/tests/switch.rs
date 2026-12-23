//! Needs the humanoid's body: `python -m robots_gym.get humanoid`.

use bevy::prelude::*;
use engine::prelude::*;
use humanoid::{Course, Fresh, Humanoid, Lane, Networks, begin, follow, humanoid, tiny_network};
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
            arenas: vec!["sprint".into()],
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

#[test]
fn a_network_that_training_writes_again_is_read_by_itself() {
    let humanoid = match humanoid() {
        Ok(humanoid) => humanoid,
        Err(error) => return eprintln!("skipped: {error}"),
    };
    let folder = std::env::temp_dir().join(format!("fresh-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut fresh = Fresh::new(&humanoid, 0.05);
    let mut app = headless_app(5);
    app.insert_resource(Networks::find(&folder));
    app.insert_resource(Course {
        seed: 5,
        level: 0.5,
        arenas: vec!["sprint".into()],
    });
    app.insert_resource(humanoid);
    app.finish();
    app.cleanup();
    let robot = begin(app.world_mut()).unwrap();
    let mut networks = app.world_mut().remove_resource::<Networks>().unwrap();
    let world = app.world();
    let (humanoid, brain) = (
        world.resource::<Humanoid>(),
        world.get::<Brain>(robot).unwrap(),
    );
    let (inputs, outputs) = brain.whole_size();

    let file = folder.join("whole-new.bin");
    std::fs::write(&file, tiny_network(inputs, outputs, 0.0, 0)).unwrap();
    assert_eq!(
        fresh.look(humanoid, &mut networks, 1.0, false),
        ["found whole-new"]
    );
    networks.pick("whole-new");
    brain.choose(networks.legs()).unwrap();

    let wait = || std::thread::sleep(robots_gym::SETTLED + std::time::Duration::from_millis(300));
    std::fs::write(&file, b"half of it").unwrap();
    wait();
    let refused = format!(
        "{}: the file is cut off; kept the one before",
        file.display()
    );
    let lines = fresh.look(humanoid, &mut networks, 1.0, false);
    assert_eq!(
        (lines.len(), &lines[0], &fresh.told),
        (1, &refused, &refused)
    );
    std::fs::write(&file, tiny_network(inputs, outputs, 0.01, 1)).unwrap();
    wait();
    let read = format!("{}: read again", file.display());
    assert_eq!(fresh.look(humanoid, &mut networks, 1.0, false), [read]);
    std::fs::remove_dir_all(folder).unwrap();
}
