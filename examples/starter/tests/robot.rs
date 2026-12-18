use bevy::prelude::*;
use engine::prelude::*;
use framework::prelude::*;
use starter::{Explorer, catalog, design};

#[test]
fn robot_validates() {
    if let Err(report) = build_robot(&design(), &catalog()) {
        panic!("{report}");
    }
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
            floor_material: catalog.materials.get("concrete").cloned(),
            obstacle_material: catalog.materials.get("plywood").cloned(),
            ..default()
        },
    });
    let design = design();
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
