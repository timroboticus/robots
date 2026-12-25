//! Arenas: a lane of stations, made from a seed and a level. `fixed` has the stations of boxes that don't move,
//! which the practice on the graphics card reads from `--export`; `moving` has those for the exam and the show.

use std::f32::consts::PI;

use bevy::prelude::*;
use engine::prelude::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
pub use robots_gym::LANE_M;

pub mod clip;
pub mod exam;
pub mod export;
mod fixed;
pub mod handling;
mod moving;
pub mod picture;
pub mod warehouse;

/// Practice uses the seeds below, exams those from here on.
pub const EXAM_SEEDS: u64 = 1_000_000;
/// The most boxes that a station of the practice has.
pub const MOST_BOXES: usize = 24;
/// Flat floor before the first station, between two, and from the last to the goal.
pub(crate) const LEAD_M: std::ops::Range<f32> = 1.0..1.4;
pub(crate) const BETWEEN_M: f32 = 1.0;
const GOAL_M: f32 = 1.2;
/// From the lane's ends to the wall around the floor. With 0.5 m a network that looks saw the wall 1.7 m behind
/// the last bar of the hurdles and fell there: `terrain` passed 11 of 20, and 20 with the wall further off.
const MARGIN_M: f32 = 2.0;
/// How many stations a playground has.
const PLAYGROUND: usize = 10;

/// How the robot has to move at a station, for whatever chooses its network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gait {
    Walk,
    Crouch,
    Leap,
    Balance,
}

pub struct Kind {
    pub name: &'static str,
    /// Only boxes that don't move: the practice has it too.
    pub fixed: bool,
    pub gait: Gait,
    color: Color,
    build: fn(&mut Builder),
}

const fn kind(
    name: &'static str,
    fixed: bool,
    gait: Gait,
    rgb: [f32; 3],
    build: fn(&mut Builder),
) -> Kind {
    Kind {
        name,
        fixed,
        gait,
        color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        build,
    }
}

/// Every station. The first seven are those of `robots_gym::Ninja`.
pub const KINDS: [Kind; 30] = [
    kind(
        "sprint",
        true,
        Gait::Walk,
        [0.95, 0.95, 0.95],
        fixed::sprint,
    ),
    kind(
        "hurdles",
        true,
        Gait::Walk,
        [0.9, 0.2, 0.15],
        fixed::hurdles,
    ),
    kind("slabs", true, Gait::Walk, [0.55, 0.6, 0.65], fixed::slabs),
    kind("boxes", true, Gait::Walk, [0.2, 0.45, 0.85], fixed::boxes),
    kind("gaps", true, Gait::Leap, [0.2, 0.65, 0.3], fixed::gaps),
    kind("ramps", true, Gait::Walk, [0.95, 0.6, 0.1], fixed::ramps),
    kind("beam", true, Gait::Balance, [0.6, 0.3, 0.75], fixed::beam),
    kind(
        "stones",
        true,
        Gait::Balance,
        [0.45, 0.75, 0.7],
        fixed::stones,
    ),
    kind("stairs", true, Gait::Walk, [0.8, 0.7, 0.55], fixed::stairs),
    kind("kerbs", true, Gait::Walk, [0.35, 0.4, 0.5], fixed::kerbs),
    kind("rubble", true, Gait::Walk, [0.6, 0.45, 0.35], fixed::rubble),
    kind(
        "sideslope",
        true,
        Gait::Walk,
        [0.85, 0.75, 0.2],
        fixed::sideslope,
    ),
    kind(
        "zigzag",
        true,
        Gait::Balance,
        [0.85, 0.35, 0.6],
        fixed::zigzag,
    ),
    kind("bars", true, Gait::Crouch, [0.95, 0.85, 0.1], fixed::bars),
    kind(
        "tunnel",
        true,
        Gait::Crouch,
        [0.3, 0.3, 0.35],
        fixed::tunnel,
    ),
    kind("leap", true, Gait::Leap, [0.1, 0.7, 0.85], fixed::leap),
    kind("slalom", true, Gait::Walk, [0.95, 0.45, 0.1], fixed::slalom),
    kind(
        "corridor",
        true,
        Gait::Walk,
        [0.75, 0.8, 0.85],
        fixed::corridor,
    ),
    kind(
        "seesaw",
        false,
        Gait::Balance,
        [0.85, 0.2, 0.3],
        moving::seesaw,
    ),
    kind(
        "planks",
        false,
        Gait::Walk,
        [0.75, 0.6, 0.4],
        moving::planks,
    ),
    kind("bags", false, Gait::Walk, [0.5, 0.25, 0.2], moving::bags),
    kind(
        "carpet",
        false,
        Gait::Walk,
        [0.6, 0.15, 0.2],
        moving::carpet,
    ),
    kind(
        "warehouse",
        false,
        Gait::Walk,
        [0.85, 0.3, 0.2],
        warehouse::warehouse,
    ),
    kind(
        "pickup",
        false,
        Gait::Walk,
        [0.85, 0.3, 0.2],
        warehouse::pickup,
    ),
    kind(
        "dropoff",
        false,
        Gait::Walk,
        [0.95, 0.8, 0.1],
        warehouse::dropoff,
    ),
    kind("ice", false, Gait::Walk, [0.7, 0.9, 1.0], moving::ice),
    kind("wind", false, Gait::Walk, [0.6, 0.85, 0.95], moving::wind),
    kind("dust", false, Gait::Walk, [0.8, 0.7, 0.5], moving::dust),
    kind("box", false, Gait::Walk, [0.75, 0.55, 0.3], handling::box_),
    kind(
        "floor",
        false,
        Gait::Walk,
        [0.85, 0.3, 0.2],
        handling::floor,
    ),
];
/// How many of the last kinds a playground leaves out.
const NOT_IN_PLAYGROUND: usize = 7;

/// Index into [`KINDS`].
pub fn kind_of(name: &str) -> Result<usize, String> {
    let names = || KINDS.map(|k| k.name).join(", ");
    // `warehouse:tumbler` is a warehouse; what comes after the colon is for `carry`.
    let kind = name.split(':').next().unwrap_or(name);
    let at = KINDS.iter().position(|k| k.name == kind);
    at.ok_or_else(|| format!("no arena `{name}`; there is playground, {}", names()))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    /// To step on, like the floor.
    Ground,
    /// In the way: touching it is a collision.
    Obstacle,
    /// Only to see.
    Paint,
}

/// A box in the frame of its station: x to the right, y up, z back, the station from z = 0 on.
#[derive(Clone, Debug)]
pub struct Block {
    pub pose: Transform,
    pub size: Vec3,
    pub color: Color,
    pub role: Role,
    /// `None`: that of the arena's obstacles.
    pub friction: Option<f32>,
    /// A carpet's, see `GeomDef::rolling_m`.
    pub rolling_m: f32,
    /// At a station with something to carry, what it is: `table`, `shelf`, `mat` or `pallet`.
    pub what: &'static str,
}

/// A thing to carry, as it stands at first in the frame of its station.
#[derive(Clone, Debug)]
pub struct Load {
    /// Of its body.
    pub name: &'static str,
    /// Its middle, and half its size: across the lane, up and along it.
    pub at: Vec3,
    pub half: Vec3,
    pub kg: f32,
    pub friction: f32,
    /// Too wide for one gripper.
    pub both_hands: bool,
    /// It is in its place within this of its mark.
    pub within_m: f32,
}

#[derive(Clone)]
pub struct Station {
    /// Index into [`KINDS`].
    pub kind: usize,
    pub blocks: Vec<Block>,
    /// Things that move, in the same frame.
    pub loose: Vec<BodyDef>,
    pub length_m: f32,
    /// Along the station, from and to: there the bare floor is out of bounds.
    pub voids: Vec<(f32, f32)>,
    /// What to follow: along, and to the right of the middle.
    pub path: Vec<Vec2>,
    pub weather: Option<Weather>,
    pub load: Option<Load>,
    /// Where the middle of the bottom of a thing should end. A thing of a station without one goes to the next
    /// station that has a mark alone.
    pub mark: Option<Vec3>,
}

impl Station {
    /// The same for a kind, seed and level every time, wherever it then stands in a lane.
    pub fn new(kind: usize, seed: u64, level: f32) -> Self {
        let mut builder = Builder {
            rng: ChaCha8Rng::seed_from_u64(seed ^ ((kind as u64 + 1) << 40)),
            seed,
            level: level.clamp(0.0, 1.0),
            color: KINDS[kind].color,
            station: Station {
                kind,
                blocks: Vec::new(),
                loose: Vec::new(),
                length_m: 0.0,
                voids: Vec::new(),
                path: Vec::new(),
                weather: None,
                load: None,
                mark: None,
            },
        };
        (KINDS[kind].build)(&mut builder);
        let mut station = builder.station;
        if station.path.is_empty() {
            station.path = vec![Vec2::ZERO, Vec2::new(station.length_m, 0.0)];
        }
        station
    }

    pub fn solids(&self) -> impl Iterator<Item = &Block> {
        self.blocks.iter().filter(|b| b.role != Role::Paint)
    }

    /// From where to where along the station each box reaches that is higher than a mat.
    fn spans(&self) -> impl Iterator<Item = (f32, f32, &Block)> {
        let high = |b: &&Block| b.pose.translation.y + b.size.y / 2.0 > 0.015;
        self.solids().filter(high).map(|b| {
            let reach = (b.pose.rotation * Vec3::X).z.abs() * b.size.x
                + (b.pose.rotation * Vec3::Y).z.abs() * b.size.y
                + (b.pose.rotation * Vec3::Z).z.abs() * b.size.z;
            let middle = -b.pose.translation.z;
            (middle - reach / 2.0, middle + reach / 2.0, b)
        })
    }

    /// How far into the station the first thing begins that isn't flat floor: a box higher than a mat, or where
    /// the floor is out of bounds. 0 where there is none.
    pub fn first_edge_m(&self) -> f32 {
        let boxes = self.spans().map(|s| s.0);
        let first = boxes.chain(self.voids.iter().map(|v| v.0)).reduce(f32::min);
        first.unwrap_or(0.0).max(0.0)
    }
}

/// Places boxes by how far along the station they are, to the right of its middle, and how high.
pub(crate) struct Builder {
    rng: ChaCha8Rng,
    seed: u64,
    level: f32,
    color: Color,
    station: Station,
}

impl Builder {
    fn lerp(&self, easy: f32, hard: f32) -> f32 {
        easy + (hard - easy) * self.level
    }

    /// Always one draw, so that a seed keeps its station at every level.
    fn uniform(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.rng.random::<f32>()
    }

    /// 1 or -1.
    fn side(&mut self) -> f32 {
        if self.rng.random::<bool>() { 1.0 } else { -1.0 }
    }

    fn block(&mut self, pose: Transform, size: Vec3, role: Role) -> &mut Block {
        self.station.blocks.push(Block {
            pose,
            size,
            color: self.color,
            role,
            friction: None,
            rolling_m: 0.0,
            what: "",
        });
        self.station.blocks.last_mut().expect("just added")
    }

    /// By the middle of its top.
    fn tilted(&mut self, along: f32, aside: f32, top: f32, size: Vec3, turn: Quat) -> &mut Block {
        let top = Vec3::new(aside, top, -along);
        let pose = Transform::from_translation(top - turn * Vec3::Y * size.y / 2.0);
        self.block(pose.with_rotation(turn), size, Role::Ground)
    }

    /// Standing on the floor from `along` on, its middle `aside`.
    fn ground(&mut self, along: f32, long: f32, aside: f32, wide: f32, high: f32) -> &mut Block {
        let size = Vec3::new(wide, high, long);
        self.tilted(along + long / 2.0, aside, high, size, Quat::IDENTITY)
    }

    /// In the way, from `low` to `high` above the floor.
    fn obstacle(&mut self, along: f32, long: f32, aside: f32, wide: f32, low: f32, high: f32) {
        let size = Vec3::new(wide, high - low, long);
        self.tilted(along + long / 2.0, aside, high, size, Quat::IDENTITY)
            .role = Role::Obstacle;
    }

    fn line(&mut self, along: f32) {
        self.ground(along - 0.04, 0.08, 0.0, LANE_M, 0.002).role = Role::Paint;
    }

    fn path(&mut self, along: f32, aside: f32) {
        self.station.path.push(Vec2::new(along, aside));
    }
}

/// A lane of stations in an arena.
#[derive(Clone)]
pub struct Arena {
    /// Each with where it begins along the lane.
    pub stations: Vec<(Station, f32)>,
    pub start: Vec2,
    pub heading: f32,
    pub goal: Vec2,
    /// From the start to the goal.
    pub length_m: f32,
    /// Side of the floor that holds it.
    pub size_m: f32,
    /// Of the whole lane: along, and to the right.
    pub path: Vec<Vec2>,
    pub level: f32,
}

/// The kinds for the names of `--arena`: stations in their order, or `playground` for a mix that the seed draws.
pub fn kinds(names: &[String], seed: u64) -> Result<Vec<usize>, String> {
    let mut kinds = Vec::new();
    for name in names {
        if name == "playground" {
            let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x706c6179);
            // Each at most once. Ice, wind and dust are weather for the whole arena, a pickup needs its dropoff,
            // and a box or a thing on the floor only a network for the whole body carries: only by their own names.
            let mut all: Vec<usize> = (1..KINDS.len() - NOT_IN_PLAYGROUND).collect();
            for _ in 0..PLAYGROUND {
                kinds.push(all.swap_remove(rng.random_range(0..all.len())));
            }
        } else {
            kinds.push(kind_of(name)?);
        }
    }
    if kinds.is_empty() {
        return Err("an arena needs at least one station".into());
    }
    Ok(kinds)
}

impl Arena {
    pub fn new(names: &[String], seed: u64, level: f32) -> Result<Self, String> {
        Ok(Self::of(&kinds(names, seed)?, seed, level))
    }

    /// The lane goes through the middle of the floor, any way round. A lone station has the seed itself, as in
    /// the export.
    pub fn of(kinds: &[usize], seed: u64, level: f32) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x6c616e65);
        let mut along = rng.random_range(LEAD_M);
        let heading = rng.random_range(-PI..PI);
        let mut stations = Vec::new();
        let mut path = vec![Vec2::ZERO];
        for (i, kind) in kinds.iter().enumerate() {
            if i > 0 {
                along += BETWEEN_M;
            }
            let station = Station::new(*kind, seed + 7919 * i as u64, level);
            path.extend(station.path.iter().map(|p| *p + Vec2::X * along));
            let from = along;
            along += station.length_m;
            stations.push((station, from));
        }
        let length_m = along + GOAL_M;
        path.push(Vec2::new(length_m, 0.0));
        let ahead = (Quat::from_rotation_y(heading) * Vec3::NEG_Z).xz();
        let start = -ahead * length_m / 2.0;
        Self {
            stations,
            start,
            heading,
            goal: start + ahead * length_m,
            length_m,
            size_m: (length_m + 2.0 * MARGIN_M).hypot(LANE_M + 1.0) + 0.1,
            path,
            level,
        }
    }

    /// Where a robot starts, facing along the lane.
    pub fn start_pose(&self) -> Transform {
        Transform::from_xyz(self.start.x, 0.0, self.start.y)
            .with_rotation(Quat::from_rotation_y(self.heading))
    }

    /// The frame of a station that begins `from` along the lane, in the world.
    pub fn frame(&self, from: f32) -> Transform {
        self.start_pose() * Transform::from_xyz(0.0, 0.0, -from)
    }

    /// Every box in the world.
    pub fn blocks(&self) -> impl Iterator<Item = Block> {
        self.stations.iter().flat_map(|(station, from)| {
            let frame = self.frame(*from);
            station.blocks.iter().map(move |block| Block {
                pose: frame * block.pose,
                ..block.clone()
            })
        })
    }

    /// How far a place is along the lane from the start, and to the right of its middle.
    pub fn along_aside(&self, at: Vec2) -> (f32, f32) {
        let turn = Quat::from_rotation_y(self.heading);
        let off = at - self.start;
        (
            off.dot((turn * Vec3::NEG_Z).xz()),
            off.dot((turn * Vec3::X).xz()),
        )
    }

    /// The station at hand: each also has half of the flat floor before and after it.
    pub fn station_at(&self, along: f32) -> &(Station, f32) {
        let passed = |s: &&(Station, f32)| along >= s.1 + s.0.length_m + BETWEEN_M / 2.0;
        let at = self.stations.iter().take_while(passed).count();
        &self.stations[at.min(self.stations.len() - 1)]
    }

    /// How to move here. A crouch begins `before` a station that needs one, and ends as much behind it.
    pub fn gait_at(&self, along: f32, before: f32) -> Gait {
        let near = |(station, from): &&(Station, f32)| {
            (from - before..from + station.length_m + before).contains(&along)
        };
        let gait = |(station, _): &(Station, f32)| KINDS[station.kind].gait;
        self.stations.iter().find(near).map_or(Gait::Walk, gait)
    }

    /// Every thing to carry with its mark, each in the world: the frame of its station with the thing, and where
    /// the middle of its bottom should end.
    pub fn loads(&self) -> Vec<(Transform, &Load, Vec3)> {
        let stations = self.stations.iter().enumerate();
        let loads = stations.filter_map(|(i, (station, from))| {
            let load = station.load.as_ref()?;
            let alone = |(s, _): &&(Station, f32)| s.load.is_none() && s.mark.is_some();
            let (to, mark) = match station.mark {
                Some(mark) => (*from, mark),
                None => {
                    let (next, from) = self.stations[i + 1..].iter().find(alone)?;
                    (*from, next.mark?)
                }
            };
            Some((
                self.frame(*from),
                load,
                self.frame(to).transform_point(mark),
            ))
        });
        loads.collect()
    }

    /// Whether the bare floor is out of bounds here.
    pub fn void_at(&self, along: f32) -> bool {
        self.stations.iter().any(|(station, from)| {
            let voids = &mut station.voids.iter();
            voids.any(|(a, b)| (from + a..from + b).contains(&along))
        })
    }

    /// Where the path is, to the right of the middle of the lane, and which way it goes there (to the right, rad).
    pub fn path_at(&self, along: f32) -> (f32, f32) {
        let next = self.path.iter().position(|p| p.x > along);
        let next = next.unwrap_or(self.path.len() - 1).max(1);
        let (a, b) = (self.path[next - 1], self.path[next]);
        let share = ((along - a.x) / (b.x - a.x).max(1e-3)).clamp(0.0, 1.0);
        (a.y + share * (b.y - a.y), f32::atan2(b.y - a.y, b.x - a.x))
    }

    /// Height of the highest top below a place, or of the floor. Things that move don't count.
    pub fn height_at(&self, at: Vec2) -> f32 {
        let from = Vec3::new(at.x, 10.0, at.y);
        let tops = self.blocks().filter(|b| b.role == Role::Ground);
        tops.filter_map(|block| {
            // The ray straight down, in the frame of the box.
            let back = block.pose.rotation.inverse();
            let (origin, down) = (back * (from - block.pose.translation), back * Vec3::NEG_Y);
            let (mut enter, mut leave) = (f32::NEG_INFINITY, f32::INFINITY);
            for axis in 0..3 {
                let half = block.size[axis] / 2.0;
                if down[axis].abs() < 1e-6 {
                    if origin[axis].abs() > half {
                        return None;
                    }
                    continue;
                }
                let (a, b) = (
                    (-half - origin[axis]) / down[axis],
                    (half - origin[axis]) / down[axis],
                );
                enter = enter.max(a.min(b));
                leave = leave.min(a.max(b));
            }
            (enter <= leave).then_some(from.y - enter)
        })
        .fold(0.0, f32::max)
    }

    /// The weather of the first station that has any.
    pub fn weather(&self) -> Weather {
        let weather = self.stations.iter().find_map(|(s, _)| s.weather);
        let mut weather = weather.unwrap_or_default();
        // Stations give the wind in their own frame.
        weather.wind_mps = Quat::from_rotation_y(self.heading) * weather.wind_mps;
        weather
    }

    pub fn spawn(&self, commands: &mut Commands, material: &MaterialSpec) {
        for (station, from) in &self.stations {
            let (frame, name) = (self.frame(*from), KINDS[station.kind].name);
            for block in &station.blocks {
                let (shape, pose) = (Shape::Box(block.size), frame * block.pose);
                if block.role == Role::Paint {
                    commands.spawn((ShapeVisual::new(shape, block.color), pose));
                    continue;
                }
                let mut material = material.clone();
                material.friction = block.friction.unwrap_or(material.friction);
                let mut geom = GeomDef::new(name, shape, 0.0, material).colored(block.color);
                geom.rolling_m = block.rolling_m;
                let mut solid = commands.spawn((Name::new(name), StaticGeom(geom), pose));
                if block.role == Role::Ground {
                    solid.insert(Floor);
                }
            }
            for body in &station.loose {
                let mut body = body.clone();
                body.pose = frame * body.pose;
                commands.spawn(BodyTree(body));
            }
        }
        let post = Shape::Box(Vec3::new(0.06, 1.0, 0.06));
        let aside = Quat::from_rotation_y(self.heading) * Vec3::X * (LANE_M / 2.0 + 0.1);
        for side in [-1.0, 1.0] {
            let at = Vec3::new(self.goal.x, 0.5, self.goal.y) + side * aside;
            commands.spawn((
                ShapeVisual::new(post.clone(), Color::srgb(0.95, 0.8, 0.1)),
                Transform::from_translation(at),
            ));
        }
    }
}
