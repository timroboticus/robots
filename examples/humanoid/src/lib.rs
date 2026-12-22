//! The humanoid on a course, and the networks that it can switch between.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use engine::prelude::*;
use robots_gym::{Brain, Legged, Legs, Ninja, robots};

/// What it can walk with, and which of them it uses.
#[derive(Resource)]
pub struct Networks {
    pub all: Vec<(String, Legs)>,
    pub now: usize,
}

impl Networks {
    /// Those that come with the robot, then every `.bin` file in `folder`.
    pub fn find(folder: &Path) -> Self {
        let mut all = vec![
            ("own".to_string(), Legs::Own),
            ("walk".to_string(), Legs::Walk),
            ("stairs".to_string(), Legs::Stairs),
            ("agility".to_string(), Legs::Agility),
        ];
        let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
        let mut files: Vec<PathBuf> = files.map(|f| f.path()).collect();
        files.retain(|f| f.extension().is_some_and(|e| e == "bin"));
        files.sort();
        for file in files {
            let name = file.file_stem().unwrap().to_string_lossy().into_owned();
            all.push((name, Legs::File(file)));
        }
        Self { all, now: 3 }
    }

    /// Uses one by its name, or a file.
    pub fn pick(&mut self, name: &str) {
        self.now = match self.all.iter().position(|(n, _)| n == name) {
            Some(i) => i,
            None => {
                self.all.push((name.to_string(), Legs::File(name.into())));
                self.all.len() - 1
            }
        };
    }

    pub fn legs(&self) -> &Legs {
        &self.all[self.now].1
    }
}

/// Which course to build.
#[derive(Resource, Clone)]
pub struct Course {
    pub seed: u64,
    /// 0 to 1.
    pub level: f32,
    /// `None` for all of them.
    pub stations: Option<Vec<String>>,
}

#[derive(Resource)]
pub struct Humanoid(pub Legged);

/// The course that it is on.
#[derive(Resource)]
pub struct Lane(pub Ninja);

/// The humanoid, with its body from `$ROBOTS_BODIES` or where `python -m robots_gym.get humanoid` puts it.
pub fn humanoid() -> Result<Humanoid, String> {
    let bodies = std::env::var_os("ROBOTS_BODIES").map(PathBuf::from);
    let cache = || {
        let cache = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from);
        let home = || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cache");
        cache.unwrap_or_else(home).join("robots/robots")
    };
    let bodies = bodies.unwrap_or_else(cache);
    Legged::load(&robots().join("humanoid.ron"), &bodies).map(Humanoid)
}

type OfTheWorld = (
    Or<(With<StaticGeom>, With<BodyTree>, With<ShapeVisual>)>,
    Without<ChildOf>,
);

/// Clears the world, then builds the course with the humanoid at its start.
pub fn begin(world: &mut World) -> Result<Entity, String> {
    let course = world.resource::<Course>().clone();
    let (lane, size) = Ninja::course(course.seed, course.level, course.stations.as_deref())?;
    let old: Vec<Entity> = world
        .query_filtered::<Entity, OfTheWorld>()
        .iter(world)
        .collect();
    for entity in old {
        world.despawn(entity);
    }
    reseed(world, course.seed);

    let floor = ArenaConfig {
        size,
        obstacle_count: 0,
        ..default()
    }
    .with_materials(&parts::catalog(), "concrete", "plywood")?;
    let arena = ArenaLayout::generate(0, &floor)?;
    let wood = floor.obstacle_material.as_ref().expect("just set");
    let start = lane.start_pose();
    let robot = world.resource_scope(|world, humanoid: Mut<Humanoid>| {
        let mut commands = world.commands();
        arena.spawn(&mut commands, &floor);
        lane.spawn(&mut commands, wood);
        let robot = humanoid.0.spawn(&mut commands, start);
        world.flush();
        robot
    });
    world.insert_resource(Lane(lane));
    let brain = world.get::<Brain>(robot).expect("a humanoid has one");
    brain.choose(world.resource::<Networks>().legs())?;
    Ok(robot)
}

/// Keeps it in the middle of the lane at `mps` and stops it at the goal: ahead (m/s), turning right (rad/s) and to
/// the right (m/s). It uses the true place of the robot, which a real one would have to find out itself.
pub fn follow(lane: &Ninja, robot: &Transform, mps: f32) -> [f32; 3] {
    let (along, aside) = lane.along_aside(robot.translation.xz());
    let ahead = robot.rotation * Vec3::NEG_Z;
    let heading = f32::atan2(-ahead.x, -ahead.z);
    let off = lane.heading + aside.clamp(-0.4, 0.4) - heading;
    let off = f32::atan2(off.sin(), off.cos());
    let mps = if along < lane.length_m { mps } else { 0.0 };
    [mps, -(1.5 * off).clamp(-0.75, 0.75), 0.0]
}
