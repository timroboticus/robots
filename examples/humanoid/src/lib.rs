//! The humanoid on a course, and the networks that it can switch between.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use engine::prelude::*;
use framework::prelude::JointedDesign;
use objects::Objects;
use robots_gym::{Brain, Legged, Legs, robots};

use arenas::{Arena, KINDS};

pub mod arenas;
pub mod carry;
pub mod conductor;
pub mod tasks;
pub mod vision;

/// Walks with its head up where the floor is flat, and takes `agility.bin`, which looks down, for the rest.
const LOOKOUT: &str = "lookout";

/// A network that moves the whole body: `whole.bin` in the folder of networks, any file there whose name begins
/// like that, or `whole:FILE`.
pub const WHOLE: &str = "whole";

fn file(name: &str, file: PathBuf) -> Legs {
    if name.starts_with(WHOLE) {
        Legs::Whole(file)
    } else {
        Legs::File(file)
    }
}

/// A network of one layer for tests: with `scale` 0 it answers nothing, otherwise its weights are random, as
/// large as that. The same for a seed every time.
pub fn tiny_network(inputs: usize, outputs: usize, scale: f32, seed: u64) -> Vec<u8> {
    use rand::{Rng, SeedableRng};
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
    let sizes = [1, outputs as u32, inputs as u32];
    let mut bytes: Vec<u8> = sizes.iter().flat_map(|n| n.to_le_bytes()).collect();
    for _ in 0..outputs * (inputs + 1) {
        let weight = scale * rng.random_range(-1.0f32..1.0);
        bytes.extend(weight.to_le_bytes());
    }
    bytes
}

/// What it can walk with, and which of them it uses.
#[derive(Resource)]
pub struct Networks {
    pub all: Vec<(String, Legs)>,
    pub now: usize,
    folder: PathBuf,
}

impl Networks {
    /// Those that come with the robot, then every `.bin` file in `folder`.
    pub fn find(folder: &Path) -> Self {
        let all = vec![
            ("own".to_string(), Legs::Own),
            ("walk".to_string(), Legs::Walk),
            ("stairs".to_string(), Legs::Stairs),
            ("agility".to_string(), Legs::Agility),
            (LOOKOUT.to_string(), Legs::Agility),
            (conductor::CONDUCTOR.to_string(), Legs::Agility),
        ];
        let mut found = Self {
            all,
            now: 3,
            folder: folder.to_path_buf(),
        };
        found.find_new();
        if !found.all.iter().any(|(name, _)| name == WHOLE) {
            let whole = Legs::Whole(folder.join("whole.bin"));
            found.all.push((WHOLE.into(), whole));
        }
        found
    }

    /// Adds the `.bin` files that have come into the folder since, and names them.
    pub fn find_new(&mut self) -> Vec<String> {
        let files = std::fs::read_dir(&self.folder)
            .into_iter()
            .flatten()
            .flatten();
        let mut files: Vec<PathBuf> = files.map(|f| f.path()).collect();
        files.retain(|f| f.extension().is_some_and(|e| e == "bin"));
        files.sort();
        let mut new = Vec::new();
        for path in files {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            if !self.all.iter().any(|(known, _)| *known == name) {
                self.all.push((name.clone(), file(&name, path)));
                new.push(name);
            }
        }
        new
    }

    /// Uses one by its name, or a file.
    pub fn pick(&mut self, name: &str) {
        self.now = match self.all.iter().position(|(n, _)| n == name) {
            Some(i) => i,
            None => {
                let path = name.strip_prefix("whole:").unwrap_or(name);
                let stem = Path::new(path).file_stem().unwrap_or_default();
                let legs = match name.starts_with("whole:") {
                    true => Legs::Whole(path.into()),
                    false => file(&stem.to_string_lossy(), path.into()),
                };
                self.all.push((name.to_string(), legs));
                self.all.len() - 1
            }
        };
    }

    pub fn legs(&self) -> &Legs {
        &self.all[self.now].1
    }

    /// The network and the share of the speed asked for, `along` this far on the lane at `mps`.
    pub fn plan(&self, lane: &Arena, along: f32, mps: f32) -> (&Legs, f32) {
        if self.all[self.now].0 == conductor::CONDUCTOR {
            conductor::plan(self, lane, along, mps)
        } else {
            (self.legs_at(lane, along), 1.0)
        }
    }

    /// The same, `along` this far on the lane.
    pub fn legs_at(&self, lane: &Arena, along: f32) -> &Legs {
        // Any later and its head isn't down yet at the first hurdle.
        let near = |(station, from): &(arenas::Station, f32)| {
            let span = from - 2.0..from + station.length_m + 0.3;
            KINDS[station.kind].name != "sprint" && span.contains(&along)
        };
        if self.all[self.now].0 == LOOKOUT && !lane.stations.iter().any(near) {
            &Legs::Walk
        } else {
            self.legs()
        }
    }
}

/// Keeps the networks as their files are: those of the robot and those chosen from files, such as a `policy.bin`
/// that a training writes anew every few minutes. A file that can't be read as a network is refused, and the robot
/// goes on with the one before.
#[derive(Resource)]
pub struct Fresh {
    watch: robots_gym::Watch,
    /// How often it looks for new files in the folder of networks (s), and when it last did.
    every_s: f32,
    looked_s: f32,
    /// The last thing that it did, for the window.
    pub told: String,
}

impl Fresh {
    /// Looks at the files every so often.
    pub fn new(humanoid: &Humanoid, every_s: f32) -> Self {
        let every = std::time::Duration::from_secs_f32(every_s.max(0.05));
        Self {
            watch: humanoid.legged.networks().watch(every),
            every_s,
            looked_s: 0.0,
            told: String::new(),
        }
    }

    /// What changed since the last call, each as a line. With `all`, every file is read again now.
    pub fn look(
        &mut self,
        humanoid: &Humanoid,
        networks: &mut Networks,
        now_s: f32,
        all: bool,
    ) -> Vec<String> {
        let mut reloads = self.watch.reloads();
        if all {
            reloads = humanoid.legged.networks().reload();
        }
        let mut lines: Vec<String> = reloads.iter().map(|r| r.to_string()).collect();
        if all || now_s - self.looked_s >= self.every_s {
            self.looked_s = now_s;
            let new = networks.find_new();
            lines.extend(new.iter().map(|name| format!("found {name}")));
        }
        let refused = reloads.iter().find(|r| r.result.is_err());
        if let Some(line) = refused.map(|r| r.to_string()).or(lines.last().cloned()) {
            self.told = line;
        }
        lines
    }
}

/// Where the head looks by itself: about 12 degrees down. It rests at 30, and 1 is 30 up.
pub const HEAD: f32 = 0.3;

/// Which course to build.
#[derive(Resource, Clone)]
pub struct Course {
    pub seed: u64,
    /// 0 to 1.
    pub level: f32,
    /// Names of stations, or `playground`.
    pub arenas: Vec<String>,
}

impl Course {
    /// The stations of `--arena`, or the seven of the ninja course.
    pub fn named(names: Option<&str>) -> Vec<String> {
        let names = names.unwrap_or("sprint,hurdles,slabs,boxes,gaps,ramps,beam");
        names.split(',').map(String::from).collect()
    }
}

#[derive(Resource)]
pub struct Humanoid {
    pub legged: Legged,
    /// The links that its roles call feet, left first.
    pub feet: Vec<String>,
    /// The link that carries the head's camera, and where the camera is on it.
    pub eye: Option<(String, Vec3)>,
}

/// Where the camera on the head of `robot` is in the world, looking along -Z.
pub fn eye(world: &World, robot: Entity) -> Option<Transform> {
    let (link, at) = world.get_resource::<Humanoid>()?.eye.as_ref()?;
    let link = world.get::<TreeBodies>(robot)?.0.get(link)?;
    let pose = world.get::<Transform>(*link)?;
    Some(Transform::from_translation(pose.transform_point(*at)).with_rotation(pose.rotation))
}

/// Every shape of everything that moves, as a box around it in the world: for drawing.
pub fn shapes(world: &mut World) -> Vec<(Transform, Vec3, Color)> {
    let mut bodies = world.query_filtered::<(&Transform, &Children), With<SimBody>>();
    let mut shapes = world.query::<(&Transform, &ShapeVisual)>();
    let mut found = Vec::new();
    for (pose, children) in bodies.iter(world) {
        for (local, visual) in children.iter().filter_map(|c| shapes.get(world, c).ok()) {
            let (size, middle) = match &visual.shape {
                Shape::Box(size) => (*size, Vec3::ZERO),
                Shape::Sphere(radius) => (Vec3::splat(2.0 * radius), Vec3::ZERO),
                Shape::Cylinder { radius, length } => {
                    (Vec3::new(2.0 * radius, *length, 2.0 * radius), Vec3::ZERO)
                }
                Shape::Mesh(mesh) => {
                    let (low, high) = mesh.bounds();
                    (high - low, (low + high) / 2.0)
                }
                Shape::Heightfield(_) => continue,
            };
            let pose = *pose * *local * Transform::from_translation(middle);
            found.push((pose, size, visual.color));
        }
    }
    found
}

/// The lowest middle of a shape of each foot of `robot` in the world, left first. The practice has the same.
pub fn feet(world: &mut World, robot: Entity) -> Vec<Vec3> {
    let names = world.resource::<Humanoid>().feet.clone();
    let mut bodies = world.query::<(&SimBody, &Transform, &Children)>();
    let mut shapes = world.query_filtered::<&Transform, With<ShapeVisual>>();
    let lowest = |name: &String| {
        let mut mine = bodies
            .iter(world)
            .filter(|(b, ..)| b.tree == robot && b.name == *name);
        let (_, pose, children) = mine.next()?;
        let middles = children.iter().filter_map(|c| shapes.get(world, c).ok());
        let middles = middles.map(|shape| pose.transform_point(shape.translation));
        middles.min_by(|a, b| a.y.total_cmp(&b.y))
    };
    names.iter().filter_map(lowest).collect()
}

/// Real things to put beside the lane.
#[derive(Resource)]
pub struct Things(pub Objects);

/// Classes that both our objects and COCO, which detectors learn, have.
const BESIDE: [&str; 16] = [
    "potted plant",
    "sports ball",
    "chair",
    "teddy bear",
    "suitcase",
    "dog",
    "backpack",
    "fire hydrant",
    "bottle",
    "cat",
    "laptop",
    "vase",
    "microwave",
    "bowl",
    "elephant",
    "cup",
];
/// From one thing to the next along the lane, and from the lane to a thing.
const APART_M: f32 = 1.3;
const CLEAR_M: f32 = 0.15;

impl Things {
    /// On both sides in turn, loose, so that they fall over when it runs into them.
    fn spawn(&self, commands: &mut Commands, lane: &Arena, seed: u64) {
        let turn = Quat::from_rotation_y(lane.heading);
        let count = ((lane.length_m - 1.5) / APART_M) as usize;
        for i in 0..count {
            let class = BESIDE[(i + seed as usize) % BESIDE.len()];
            let kinds = self.0.all.iter().filter(|o| o.spec.class == class);
            let kinds: Vec<_> = kinds.collect();
            if kinds.is_empty() {
                continue;
            }
            let object = kinds[(i + seed as usize) % kinds.len()];
            let (low, high) = object.mesh.bounds();
            let half = (high - low).xz().length() / 2.0;
            let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
            let aside = side * (robots_gym::LANE_M / 2.0 + CLEAR_M + half);
            let along = 1.5 + i as f32 * APART_M;
            // Its tables and shelves stand there.
            let (station, _) = lane.station_at(along);
            if KINDS[station.kind].name == arenas::warehouse::WAREHOUSE {
                continue;
            }
            let at =
                Vec3::new(lane.start.x, 0.0, lane.start.y) + turn * Vec3::new(aside, 0.0, -along);
            // Its front to the robot that comes.
            let turned = turn * Quat::from_rotation_y(std::f32::consts::PI - 0.4 * side);
            let middle = (low + high) / 2.0;
            let foot = Vec3::new(middle.x, low.y - 0.002, middle.z);
            let pose = Transform::from_translation(at - turned * foot).with_rotation(turned);
            let material = MaterialSpec {
                id: object.spec.id.clone(),
                friction: object.spec.friction.unwrap_or(0.5),
                source: "estimate".into(),
                ..default()
            };
            let shape = Shape::Mesh(object.mesh.clone());
            let mut body = BodyDef::new(&object.spec.id, JointDef::Free).at(pose);
            body.geoms
                .push(GeomDef::new("object", shape, object.spec.mass_kg, material));
            commands.spawn(BodyTree(body));
        }
    }
}

/// The course that it is on.
#[derive(Resource)]
pub struct Lane(pub Arena);

/// The humanoid with its hands and knee pads, with its body from `$ROBOTS_BODIES` or where `python -m robots_gym.get humanoid` puts it.
pub fn humanoid() -> Result<Humanoid, String> {
    let bodies = std::env::var_os("ROBOTS_BODIES").map(PathBuf::from);
    let cache = || {
        let cache = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from);
        let home = || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cache");
        cache.unwrap_or_else(home).join("robots/robots")
    };
    let bodies = bodies.unwrap_or_else(cache);
    let file = robots().join("humanoid.ron");
    let wrong = |e: String| format!("{}: {e}", file.display());
    let design = std::fs::read_to_string(&file).map_err(|e| wrong(e.to_string()))?;
    let design = JointedDesign::from_ron(&design).map_err(|e| wrong(e.to_string()))?;
    let camera = design
        .roles
        .head
        .as_ref()
        .and_then(|head| head.camera.clone());
    let mount = design
        .mounts
        .iter()
        .find(|mount| Some(&mount.part) == camera.as_ref());
    let eye = mount.map(|mount| {
        let at = mount.outside.map_or(Vec3::ZERO, |place| place.position_m);
        (mount.link.clone(), at)
    });
    Ok(Humanoid {
        legged: Legged::with_hands(&file, &bodies)?,
        feet: design.roles.legs.into_iter().map(|leg| leg.foot).collect(),
        eye,
    })
}

type OfTheWorld = (
    Or<(
        With<StaticGeom>,
        With<BodyTree>,
        With<SimBody>,
        With<ShapeVisual>,
    )>,
    Without<ChildOf>,
);

/// Clears the world, then builds the course with the humanoid at its start.
pub fn begin(world: &mut World) -> Result<Entity, String> {
    let course = world.resource::<Course>().clone();
    let mut lane = Arena::new(&course.arenas, course.seed, course.level)?;
    let things = world.get_resource::<Things>().map(|things| &things.0);
    let shelf = world.get_resource::<carry::Shelf>().map(|shelf| &shelf.0);
    carry::load(&mut lane, &course, things.or(shelf))?;
    let old: Vec<Entity> = world
        .query_filtered::<Entity, OfTheWorld>()
        .iter(world)
        .collect();
    for entity in old {
        world.despawn(entity);
    }
    reseed(world, course.seed);
    world.insert_resource(lane.weather());

    let floor = ArenaConfig {
        size: lane.size_m,
        obstacle_count: 0,
        ..default()
    }
    .with_materials(&parts::catalog(), "concrete", "plywood")?;
    let arena = ArenaLayout::generate(0, &floor)?;
    let wood = floor.obstacle_material.as_ref().expect("just set");
    let start = lane.start_pose();
    if let Some(things) = world.remove_resource::<Things>() {
        things.spawn(&mut world.commands(), &lane, course.seed);
        world.insert_resource(things);
    }
    let robot = world.resource_scope(|world, humanoid: Mut<Humanoid>| {
        let mut commands = world.commands();
        arena.spawn(&mut commands, &floor);
        lane.spawn(&mut commands, wood);
        let robot = humanoid.legged.spawn(&mut commands, start);
        world.flush();
        robot
    });
    let legs = world.resource::<Networks>().legs().clone();
    // A network for the whole body carries by itself.
    let whole = matches!(legs, Legs::Whole(_));
    let carrier = carry::Carrier::begin(world, &lane, &course).filter(|_| !whole);
    match carrier {
        Some(carrier) => world.insert_resource(carrier),
        None => drop(world.remove_resource::<carry::Carrier>()),
    }
    let told = world.get_resource::<tasks::Told>().copied();
    match tasks::Watch::begin(world, &lane, course.seed, told.unwrap_or_default()) {
        Some(watch) => world.insert_resource(watch),
        None => drop(world.remove_resource::<tasks::Watch>()),
    }
    world.insert_resource(Lane(lane));
    choose(world, robot, &legs)?;
    Ok(robot)
}

/// Gives the robot's joints to `legs`, with the pictures that those need.
pub fn choose(world: &mut World, robot: Entity, legs: &Legs) -> Result<(), String> {
    let brain = world.get::<Brain>(robot).expect("a humanoid has one");
    brain.choose(legs)?;
    let mut circuit = world.get_mut::<Circuit>(robot).expect("its circuit");
    circuit.set_depth_format(legs.depth_format());
    Ok(())
}

/// Keeps it on the path of the lane at `mps` and stops it at the goal: ahead (m/s), turning right (rad/s) and to
/// the right (m/s). It uses the true place of the robot, which a real one would have to find out itself.
pub fn follow(lane: &Arena, robot: &Transform, mps: f32) -> [f32; 3] {
    let (along, aside) = lane.along_aside(robot.translation.xz());
    let ahead = robot.rotation * Vec3::NEG_Z;
    let heading = f32::atan2(-ahead.x, -ahead.z);
    // Where the path is a little ahead, so that it turns in time.
    let (path, way) = lane.path_at(along + 0.3);
    let off = lane.heading - way + (aside - path).clamp(-0.4, 0.4) - heading;
    let off = f32::atan2(off.sin(), off.cos());
    let mps = if along < lane.length_m { mps } else { 0.0 };
    // Sideways too once it is 2 cm off, as far as it faces along the lane.
    let beside = aside - lane.path_at(along).0;
    let beside = beside - beside.clamp(-0.02, 0.02);
    let aside_mps = -beside.clamp(-0.2, 0.2) * off.cos().max(0.0);
    [mps, -(1.5 * off).clamp(-0.75, 0.75), aside_mps]
}
