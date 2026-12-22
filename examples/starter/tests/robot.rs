use bevy::prelude::*;
use engine::prelude::*;
use framework::check::{RobotFile, check};
use framework::prelude::*;
use starter::{Explorer, catalog, design};

#[test]
fn robot_validates() {
    if let Err(report) = build_robot(&design("my_robot.ron"), &catalog()) {
        panic!("{report}");
    }
}

#[test]
fn robots_pass_the_whole_check() {
    for file in ["my_robot.ron", "my_robot_pi.ron"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("robots")
            .join(file);
        let report = check(&RobotFile::read(&path, None, &[]).unwrap(), &catalog());
        assert!(report.passed(), "{file}: {report}");
    }
}

#[test]
fn pi_robot_is_ready_to_train() {
    let catalog = catalog();
    let design = design("my_robot_pi.ron");
    let build = build_robot(&design, &catalog).unwrap_or_else(|report| panic!("{report}"));
    assert!(
        build.wheel_base().is_some(),
        "needs encoders on both wheels"
    );
    let has_computer = design
        .electronics
        .parts
        .iter()
        .any(|p| matches!(catalog.parts[&p.part].model, Model::Computer { .. }));
    assert!(has_computer, "needs an onboard computer");

    let mut app = headless_app(0);
    app.add_plugins(ArenaPlugin {
        config: ArenaConfig {
            obstacle_count: 0,
            ..default()
        }
        .with_materials(&catalog, "concrete", "plywood")
        .unwrap(),
    });
    let pins = design.drive_pins.clone().unwrap();
    let robot = spawn_robot(
        &mut app.world_mut().commands(),
        &build,
        Transform::IDENTITY,
        RadioDrive { pins },
    );
    app.finish();
    app.cleanup();
    for _ in 0..(2.0 * TIMESTEP_HZ) as usize {
        app.update();
    }
    let pose = app.world().get::<Transform>(robot).unwrap();
    let tilt = pose.up().angle_between(Vec3::Y).to_degrees();
    let drift = pose.translation.xz().length();
    assert!(tilt < 0.5, "tilts {tilt:.2}°");
    assert!(drift < 0.02, "drifted {drift:.3} m");
}

#[test]
fn explorer_drives_without_hitting_walls() {
    let arena = 3.0;
    let catalog = catalog();
    let mut app = headless_app(0);
    app.add_plugins(ArenaPlugin {
        config: ArenaConfig {
            size: arena,
            obstacle_count: 0,
            ..default()
        }
        .with_materials(&catalog, "concrete", "plywood")
        .unwrap(),
    });
    let design = design("my_robot.ron");
    let build = build_robot(&design, &catalog).unwrap();
    let pins = design.drive_pins.clone().unwrap();
    let robot = {
        let mut commands = app.world_mut().commands();
        let explorer = Explorer::new(pins, "lidar", 0.35);
        spawn_robot(&mut commands, &build, Transform::IDENTITY, explorer)
    };
    app.finish();
    app.cleanup();
    let (mut travelled, mut closest, mut last) = (0.0, f32::INFINITY, Vec3::ZERO);
    for _ in 0..(20.0 * TIMESTEP_HZ) as usize {
        app.update();
        let p = app.world().get::<Transform>(robot).unwrap().translation;
        closest = closest.min(arena / 2.0 - p.x.abs().max(p.z.abs()));
        travelled += p.xz().distance(last.xz());
        last = p;
    }
    assert!(travelled > 5.0, "only travelled {travelled:.2} m");
    // The chassis center keeps clear of the walls (half the chassis length is 0.075 m).
    assert!(closest > 0.1, "came within {closest:.3} m of a wall");
}
