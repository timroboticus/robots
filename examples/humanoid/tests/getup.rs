//! Needs the humanoid's body: `python -m robots_gym.get humanoid`.

use bevy::prelude::*;
use engine::prelude::*;
use humanoid::conductor::Falls;
use humanoid::{Course, Networks, begin, humanoid};
use robots_gym::{Brain, Orders};

#[test]
fn a_fallen_robot_stands_again() {
    let humanoid = match humanoid() {
        Ok(humanoid) => humanoid,
        Err(error) => return eprintln!("skipped: {error}"),
    };
    let mut app = headless_app(5);
    let mut networks = Networks::find("networks".as_ref());
    networks.pick("agility");
    let legs = networks.legs().clone();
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
    app.world()
        .get::<Brain>(robot)
        .unwrap()
        .choose(&legs)
        .unwrap();

    let mut falls = Falls::default();
    for _ in 0..40 * TIMESTEP_HZ as usize {
        let world = app.world_mut();
        let brain = world.get::<Brain>(robot).unwrap();
        falls.see(brain.mode(), 1.0 / TIMESTEP_HZ as f32);
        // Backwards it falls. Once it has, it is left alone.
        let speeds = if falls.fell {
            [0.0; 3]
        } else {
            [-0.8, 0.0, 0.0]
        };
        let orders = Orders {
            speeds,
            ..default()
        };
        let command = brain.orders(&legs, &orders);
        world
            .get_mut::<Circuit>(robot)
            .unwrap()
            .send_command(command);
        app.update();
        if falls.ups > 0 {
            break;
        }
    }
    assert!(falls.fell, "it didn't fall");
    assert_eq!(falls.ups, 1, "it didn't get up");
    let up = app.world().get::<Transform>(robot).unwrap().up();
    assert!(up.y > 0.95, "{up:?}");
}
