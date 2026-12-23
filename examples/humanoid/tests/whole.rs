//! Needs the humanoid's body: `python -m robots_gym.get humanoid`.

use bevy::prelude::*;
use engine::prelude::*;
use humanoid::arenas::exam::{Try, dump, exam, whole_size};
use humanoid::tasks::{Told, Watch};
use humanoid::{Course, Networks, begin, humanoid, tiny_network};

#[test]
fn networks_that_know_nothing_are_examined() {
    let humanoid = match humanoid() {
        Ok(humanoid) => humanoid,
        Err(error) => return eprintln!("skipped: {error}"),
    };
    let (inputs, outputs) = whole_size(&humanoid.legged).unwrap();
    let folder = std::env::temp_dir().join(format!("humanoid-whole-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    // One answers nothing, one anything.
    for (name, scale) in [("whole", 0.0), ("whole-random", 0.02)] {
        let bytes = tiny_network(inputs, outputs, scale, 1);
        std::fs::write(folder.join(name).with_extension("bin"), bytes).unwrap();
    }
    let tries: Vec<Try> = [("floor", "whole"), ("box", "whole-random")]
        .into_iter()
        .map(|(arena, network)| Try {
            arena: arena.into(),
            level: 0.5,
            seed: 1_000_000,
            network: network.into(),
        })
        .collect();
    let records = exam(&tries, &folder, 0.8, Told::Once, 2).unwrap();
    let dumped = dump(&tries[1], &folder, Told::Always, 3).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(records.len(), 2);
    for record in &records {
        assert!(!record.passed && !record.lifted && record.off_m > 1.0);
        assert!(record.json().contains("\"things\":[{\"lifted\":false"));
    }
    assert_eq!(dumped.matches("\"inputs\":[").count(), 3);
    // A file for the legs alone is refused.
    assert!(dump(&tries[1], "networks".as_ref(), Told::Once, 1).is_err());
}

#[test]
fn a_box_thrown_up_was_lifted_and_dropped() {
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
            arenas: vec!["box".into()],
        });
    app.finish();
    app.cleanup();
    let robot = begin(app.world_mut()).unwrap();
    let goal = |app: &mut App| {
        let world = app.world_mut();
        let mut watch = world.remove_resource::<Watch>().unwrap();
        let goal = watch.goal(world, robot);
        world.insert_resource(watch);
        goal
    };
    assert!(goal(&mut app).is_none());
    let run = |app: &mut App, steps: usize| {
        for _ in 0..steps {
            app.update();
            let world = app.world_mut();
            let mut watch = world.remove_resource::<Watch>().unwrap();
            watch.see(world, robot);
            world.insert_resource(watch);
        }
    };
    run(&mut app, 30);
    let task = app.world().resource::<Watch>().tasks[0].clone();
    assert!(!task.lifted && !task.dropped && !task.gripped);
    let told = goal(&mut app).unwrap();
    assert!(told.thing_m[0] > 1.0 && told.thing_m[1] > 0.3);
    assert!(told.place_m[0] > told.thing_m[0] + 1.5);
    let mut physics = app.world_mut().resource_mut::<Physics>();
    physics.shove(task.thing, Vec3::Y * 2.0);
    run(&mut app, 60);
    let watch = app.world().resource::<Watch>();
    assert!(watch.tasks[0].lifted && watch.tasks[0].dropped);
    assert!(!watch.placed());
}
