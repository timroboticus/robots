//! The tests with the robot need its body: `python -m robots_gym.get humanoid`.

use bevy::prelude::*;
use engine::prelude::*;
use humanoid::arenas::export::{export, practice_box};
use humanoid::arenas::{Arena, KINDS, LANE_M, MOST_BOXES, Role, Station, exam, kind_of};
use humanoid::{Course, Networks, begin, feet, humanoid};

#[test]
fn the_export_has_what_is_spawned() {
    for (name, seed, level) in [("ramps", 3, 1.0), ("zigzag", 8, 0.7), ("bars", 11, 0.2)] {
        let kind = kind_of(name).unwrap();
        let arena = Arena::of(&[kind], seed, level);
        let mut world = World::new();
        let plywood = MaterialSpec {
            id: "plywood".into(),
            friction: 0.5,
            ..default()
        };
        arena.spawn(&mut world.commands(), &plywood);
        world.flush();
        let back = arena.frame(arena.stations[0].1).compute_affine().inverse();
        let mut spawned = world.query::<(&StaticGeom, &Transform)>();
        let spawned: Vec<[f32; 10]> = spawned
            .iter(&world)
            .map(|(geom, pose)| {
                let Shape::Box(size) = geom.0.shape else {
                    panic!("only boxes");
                };
                let pose = Transform::from_matrix(Mat4::from(back * pose.compute_affine()));
                practice_box(&pose, size)
            })
            .collect();
        let station = Station::new(kind, seed, level);
        assert_eq!(spawned.len(), station.solids().count());
        for (spawned, block) in spawned.iter().zip(station.solids()) {
            let exported = practice_box(&block.pose, block.size);
            for (a, b) in spawned.iter().zip(exported) {
                assert!((a - b).abs() < 1e-4, "{name}: {spawned:?} {exported:?}");
            }
        }
    }
    // The first hurdle of seed 0 stands on the floor at the start of its station, 2 cm high at level 0.
    let json = export(0..2);
    let hurdles = json.split("\"hurdles\"").nth(1).unwrap();
    let first = "\"boxes\":[[0.00000,0.02000,0.01000,0.80000,0.02000,0.01000,1.00000,";
    assert!(hurdles.contains(first), "{}", &hurdles[..300]);
}

#[test]
fn every_station_fits_and_leaves_the_start_free() {
    for name in &exam::all() {
        for seed in 0..200 {
            let level = seed as f32 / 199.0;
            let arena = Arena::new(std::slice::from_ref(name), seed, level).unwrap();
            assert_eq!(arena.height_at(arena.start), 0.0);
            assert_eq!(arena.height_at(arena.goal), 0.0);
            for (station, from) in &arena.stations {
                let about = &KINDS[station.kind];
                assert!(!about.fixed || station.loose.is_empty() && station.weather.is_none());
                assert!(!about.fixed || station.solids().count() <= MOST_BOXES);
                let (first, last) = (station.path[0], station.path[station.path.len() - 1]);
                assert_eq!(
                    (first, last),
                    (Vec2::ZERO, Vec2::new(station.length_m, 0.0))
                );
                assert!(station.path.is_sorted_by(|a, b| a.x < b.x), "{name}");
                for block in station.blocks.iter().filter(|b| b.role != Role::Paint) {
                    let turned = |axis: usize| (block.pose.rotation * Vec3::AXES[axis]).z.abs();
                    let reach: f32 = (0..3).map(|a| turned(a) * block.size[a] / 2.0).sum();
                    let (along, aside) = (-block.pose.translation.z, block.pose.translation.x);
                    assert!(along + from - reach > 0.4, "{name} {seed}: at the start");
                    assert!(along - reach > -0.31 && along + reach < station.length_m + 0.31);
                    assert!(aside.abs() < LANE_M / 2.0 + 0.4, "{name} {seed}: {aside}");
                }
            }
            for block in arena.blocks() {
                let far = block.pose.translation.xz().abs().max_element();
                assert!(
                    far + block.size.length() / 2.0 < arena.size_m / 2.0,
                    "{name}"
                );
            }
        }
    }
}

#[test]
fn nothing_is_inside_anything_at_the_start() {
    let humanoid = match humanoid() {
        Ok(humanoid) => humanoid,
        Err(error) => return eprintln!("skipped: {error}"),
    };
    let mut app = headless_app(0);
    app.insert_resource(Networks::find("networks".as_ref()))
        .insert_resource(humanoid);
    app.finish();
    app.cleanup();
    for name in exam::all() {
        // The robot stands on the same bare floor before every fixed station.
        let loose = name == "playground" || !KINDS[kind_of(&name).unwrap()].fixed;
        for seed in 0..if loose { 200 } else { 3 } {
            app.insert_resource(Course {
                seed,
                level: seed as f32 % 7.0 / 6.0,
                arenas: vec![name.clone()],
            });
            let robot = begin(app.world_mut()).unwrap();
            app.update();
            // On the bare floor both feet are as low as the exam's test for stepping off needs.
            let feet = feet(app.world_mut(), robot);
            assert!(
                feet.len() == 2 && feet.iter().all(|f| f.y > 0.0 && f.y < 0.05),
                "{feet:?}"
            );
            let overlaps = app.world_mut().resource_mut::<Physics>().overlaps(0.002);
            assert!(overlaps.is_empty(), "{name} {seed}: {overlaps:?}");
        }
    }
}

#[test]
fn the_path_is_on_the_beams_and_the_bank() {
    for seed in 0..20 {
        let level = seed as f32 / 19.0;
        let top = |name: &str, along: f32| {
            let arena = Arena::of(&[kind_of(name).unwrap()], seed, level);
            let along = arena.stations[0].1 + along;
            let turn = Quat::from_rotation_y(arena.heading);
            let aside = arena.path_at(along).0;
            arena.height_at(arena.start + (turn * Vec3::new(aside, 0.0, -along)).xz())
        };
        for step in 0..=40 {
            let along = 0.1 + 3.8 * step as f32 / 40.0;
            let high = top("zigzag", along);
            assert!((high - 0.1).abs() < 1e-3, "zigzag {seed} {along}: {high}");
        }
        let bank = (3.0 + 11.0 * level).to_radians();
        let high = top("sideslope", 2.0);
        assert!(
            (high - 0.3 * bank.tan()).abs() < 0.005,
            "sideslope {seed}: {high}"
        );
        assert_eq!(top("sideslope", 0.3), 0.0);
        assert!(top("stairs", 1.2) > 0.15);
    }
}

#[test]
fn the_conductor_switches_in_time() {
    use humanoid::conductor::{Skill, Unstick, legs, way_at};
    use robots_gym::Legs;
    let lane = Arena::new(&["sprint".into(), "bars".into(), "zigzag".into()], 3, 0.5).unwrap();
    // Early counts from the first bar, not from where the station begins.
    let bars = lane.stations[1].1 + lane.stations[1].0.first_edge_m();
    assert_eq!(way_at(&lane, 2.0, 0.8).skill, Skill::Walk);
    // A crouch takes 1.5 s: at 0.8 m/s that is 1.2 m.
    assert_eq!(way_at(&lane, bars - 1.5, 0.8).skill, Skill::Crouch);
    assert_eq!(way_at(&lane, bars + 1.0, 0.8).skill, Skill::Crouch);
    let beam = lane.stations[2].1;
    assert_eq!(way_at(&lane, beam + 1.0, 0.8).skill, Skill::Balance);
    assert_eq!(way_at(&lane, lane.length_m, 0.8).skill, Skill::Walk);

    let mut networks = Networks::find("no such folder".as_ref());
    let crouch = way_at(&lane, bars, 0.8);
    assert_eq!(legs(&networks, crouch), (&Legs::Agility, 1.0));
    networks.pick("crouch");
    assert!(matches!(legs(&networks, crouch), (Legs::File(_), 0.5)));

    // Asked to go and not moving for 2 s, it steps back, twice; then it stands.
    let mut unstick = Unstick::default();
    let mut commands = Vec::new();
    for _ in 0..14 * 60 {
        commands.push(unstick.speeds([0.8, 0.0, 0.0], 3.0, 1.0 / 60.0)[0]);
    }
    assert_eq!(
        (commands[60], commands[130], commands[300]),
        (0.8, -0.15, 0.8)
    );
    assert!(unstick.gave_up() && commands[839] == 0.0);
}

#[test]
fn a_clip_shows_what_the_story_tells_and_what_is_between() {
    use humanoid::arenas::clip::moments;
    let told = [4.47, 5.05, 30.0];
    let chosen = moments(&told, (0.0, 60.0), 12);
    assert_eq!(chosen.len(), 12);
    assert!(chosen.is_sorted());
    for at in [4.47, 4.77, 5.05, 5.35, 30.0, 0.0, 60.0] {
        assert!(
            chosen.iter().any(|c| (c - at).abs() < 0.01),
            "{at} in {chosen:?}"
        );
    }
    // Only of the span, and never the same moment twice.
    let short = moments(&told, (4.0, 5.0), 12);
    assert!(short.iter().all(|at| (4.0..=5.0).contains(at)));
    assert!(short.windows(2).all(|pair| pair[1] - pair[0] > 0.03));
    // More lines than pictures: some of each part of the try.
    let many: Vec<f32> = (0..100).map(|i| i as f32).collect();
    let chosen = moments(&many, (0.0, 100.0), 8);
    assert!(chosen.len() == 8 && chosen[1] < 30.0 && chosen[6] > 70.0);
}
