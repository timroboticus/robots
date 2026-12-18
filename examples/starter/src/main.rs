//! `cargo run --release -- --controller explorer|keyboard --seed N`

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

    let catalog = catalog();
    let design = design();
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

    App::new()
        .add_plugins((
            DefaultPlugins,
            SimPlugin { seed },
            ArenaPlugin {
                config: ArenaConfig {
                    size: 4.0,
                    wall_height: 0.2,
                    obstacle_count: 10,
                    floor_material: catalog.materials.get("concrete").cloned(),
                    obstacle_material: catalog.materials.get("plywood").cloned(),
                    ..default()
                },
            },
            ViewerPlugin,
            KeyboardRadioPlugin,
        ))
        .add_systems(Startup, move |mut commands: Commands| {
            let pins = design
                .drive_pins
                .clone()
                .expect("the design has drive_pins");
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
