//! `cargo run --release -- [--robot FILE] [--controller explorer|keyboard] [--seed N]
//! [--headless SECONDS]`

use bevy::prelude::*;
use engine::prelude::*;
use framework::prelude::*;
use starter::{Explorer, catalog, design};

fn arg(name: &str) -> Option<String> {
    std::env::args().skip_while(|a| a != name).nth(1)
}

fn main() {
    let seed = arg("--seed").and_then(|s| s.parse().ok()).unwrap_or(0);
    let controller = arg("--controller").unwrap_or_else(|| "explorer".into());
    let headless_s: Option<f32> = arg("--headless").map(|s| {
        s.parse()
            .expect("--headless needs a number of simulated seconds")
    });

    let catalog = catalog();
    let design = design(&arg("--robot").unwrap_or_else(|| "my_robot.ron".into()));
    let build = match build_robot(&design, &catalog) {
        Ok(build) => build,
        Err(report) => {
            eprintln!("{} does not validate:\n{report}", design.name);
            std::process::exit(1);
        }
    };
    if !build.report.issues.is_empty() {
        println!(
            "{} validates, with warnings:\n{}",
            design.name, build.report
        );
    }

    let arena = ArenaPlugin {
        config: ArenaConfig {
            size: 4.0,
            wall_height: 0.2,
            wall_thickness: 0.05,
            obstacle_count: 10,
            obstacle_min_size: 0.1,
            obstacle_max_size: 0.35,
            spawn_clearance: 0.4,
            ..default()
        }
        .with_materials(&catalog, "concrete", "plywood")
        .expect("materials in the catalog"),
    };
    let pins = design
        .drive_pins
        .clone()
        .expect("the design has drive_pins");

    if let Some(seconds) = headless_s {
        let mut app = headless_app(seed);
        app.add_plugins(arena);
        let robot = spawn_robot(
            &mut app.world_mut().commands(),
            &build,
            Transform::IDENTITY,
            Explorer::new(pins, "lidar", 0.35),
        );
        app.finish();
        app.cleanup();
        let (mut travelled, mut last) = (0.0, Vec3::ZERO);
        for step in 1..=(seconds * TIMESTEP_HZ as f32) as usize {
            app.update();
            let at = app.world().get::<Transform>(robot).unwrap().translation;
            travelled += at.xz().distance(last.xz());
            last = at;
            if step.is_multiple_of(TIMESTEP_HZ as usize) {
                let time_s = step / TIMESTEP_HZ as usize;
                println!(
                    "{time_s:4} s  x {:6.2} m  z {:6.2} m  drove {travelled:6.2} m",
                    at.x, at.z
                );
            }
        }
        return;
    }

    App::new()
        .add_plugins((
            DefaultPlugins,
            SimPlugin { seed },
            arena,
            ViewerPlugin,
            KeyboardRadioPlugin,
        ))
        .add_systems(Startup, move |mut commands: Commands| {
            let pins = pins.clone();
            let robot = match controller.as_str() {
                "keyboard" => spawn_robot(
                    &mut commands,
                    &build,
                    Transform::IDENTITY,
                    RadioDrive { pins },
                ),
                _ => spawn_robot(
                    &mut commands,
                    &build,
                    Transform::IDENTITY,
                    Explorer::new(pins, "lidar", 0.35),
                ),
            };
            commands.entity(robot).insert((
                PlayerControlled,
                CameraTarget,
                ChaseCamera {
                    distance_m: 0.6,
                    height_m: 0.35,
                },
            ));
        })
        .run();
}
