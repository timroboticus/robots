//! The job at a warehouse station, by a script: walk up to the parcel with the left forearm held ahead and the jaw
//! open, close the jaw, lift, back off, carry it along the lane, and put it down on the other table.
//!
//! It knows where the parcel, the tables and its own hand are from the simulator, not from the camera. The legs
//! walk as they always do: the arm stays near the body, where the walking network bears it.

use bevy::prelude::*;
use engine::prelude::*;
use objects::Objects;
use robots_gym::{Brain, Orders};

use crate::arenas::Arena;
use crate::arenas::warehouse::{DROPOFF, Layout, PARCEL, PICKUP, WAREHOUSE};
use crate::{Course, HEAD};

/// The left arm with its forearm ahead: the elbow's pitch and roll. The shoulder's pitch sets how high the hand is.
const ELBOW: [f32; 2] = [1.5, -0.26];
const PITCH: std::ops::RangeInclusive<f32> = -1.2..=0.6;
/// How fast the shoulder turns for a hand that is a metre too low (rad/s).
const RAISE: f32 = 5.0;
/// From the trunk to where the hand is then: ahead and to the left.
const HAND_M: Vec2 = Vec2::new(0.28, 0.29);
/// It turns to the table this far from where the hand meets the parcel.
const BEFORE_M: f32 = 0.4;
/// How far it lifts the parcel, and how high over the table it brings it.
const LIFT_M: f32 = 0.08;
const OVER_M: f32 = 0.04;
/// The jaw is this much wider than the parcel on the way to it.
const OPEN_M: f32 = 0.05;
const CARRY_MPS: f32 = 0.6;
/// It turns no faster with the parcel (rad/s): it slips out of a hand that swings.
const TURN: f32 = 0.5;
/// Wide open, to let go of it and not knock it over.
const WIDE_M: f32 = 0.2;
/// Told to walk slower than this, it stays where it is.
const SLOWEST_MPS: f32 = 0.12;
/// It goes on this far after it is told to stop.
const STOPS_M: f32 = 0.03;
/// It gives a step up after this long.
const PATIENCE_S: f32 = 15.0;
/// The arm is back at its side after this long.
const HOME_S: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// On the lane, before the first table.
    Come,
    ToParcel,
    Reach,
    Again,
    Grip,
    Lift,
    Away,
    Face,
    Carry,
    ToPlace,
    Over,
    Lower,
    Release,
    Leave,
    Turn,
    /// It stands while the arm comes back to its side.
    Home,
    Done,
    /// It ran out of patience.
    GaveUp,
}

/// Real things to carry in place of the parcel: `--arena warehouse:tumbler` takes the object `tumbler`.
#[derive(Resource)]
pub struct Shelf(pub Objects);

/// Puts the things that the names of the course ask for in place of the parcels of its warehouses.
pub fn load(lane: &mut Arena, course: &Course, objects: Option<&Objects>) -> Result<(), String> {
    let level = lane.level;
    for (i, (station, _)) in lane.stations.iter_mut().enumerate() {
        let Some((_, id)) = course.arenas.get(i).and_then(|name| name.split_once(':')) else {
            continue;
        };
        let objects = objects.ok_or("a thing to carry needs the objects: `go-task objects:get`")?;
        let object = objects.all.iter().find(|o| o.spec.id == id);
        let object = object.ok_or_else(|| format!("no object `{id}`"))?;
        let Some(parcel) = station.loose.iter_mut().find(|b| b.name == PARCEL) else {
            continue;
        };
        let layout = Layout::new(course.seed + 7919 * i as u64, level);
        let (low, high) = object.mesh.bounds();
        let foot = Vec3::new((low.x + high.x) / 2.0, low.y, (low.z + high.z) / 2.0);
        let stands = layout.parcel.with_y(layout.tops[0] + 0.002);
        parcel.pose = Transform::from_translation(stands - foot);
        let material = MaterialSpec {
            id: object.spec.id.clone(),
            friction: object.spec.friction.unwrap_or(0.5),
            source: "estimate".into(),
            ..default()
        };
        let shape = Shape::Mesh(object.mesh.clone());
        parcel.geoms = vec![GeomDef::new(PARCEL, shape, object.spec.mass_kg, material)];
    }
    Ok(())
}

/// Closing a jaw on a thing so that its slip clutch slips little: slowly until the jaw stops, then a little
/// narrower than it reads. The clutch between the servo's horn and the jaw holds 1.8 N·m. Shut at full speed,
/// the horn runs on when the jaw stops (0.14 rad at once) and creeps on with every step of the walk (0.22 rad
/// in 3 s); from then on the jaw closes that much less far. Closed like this it is 0.04 rad in 4 s.
#[derive(Clone, Copy, Debug)]
pub struct Grip {
    told_m: f32,
    was_m: f32,
    stopped: usize,
    held_m: Option<f32>,
}

/// How fast the jaw is told to close (m/s between the pads; about 0.5 rad/s).
const CLOSE_MPS: f32 = 0.05;
/// It has met the thing when it has closed slower than a quarter of that for this many steps.
const STOPPED: usize = 6;
/// And is then told to be this much narrower than it reads. With 6 mm half the parcels fell at a walk; more
/// than 1.6 cm changes nothing.
const PRESS_M: f32 = 0.01;

impl Grip {
    /// From a jaw that is `open_m` wide.
    pub fn new(open_m: f32) -> Self {
        Self {
            told_m: open_m,
            was_m: open_m,
            stopped: 0,
            held_m: None,
        }
    }

    /// The width to tell the jaw now, once for each step of the simulation. `is_m` is how wide it is by its
    /// servo's reading ([`robots_gym::Hands::width_m`]).
    pub fn close(&mut self, is_m: f32) -> f32 {
        // The servo creeps on while the jaw stays: the press is kept, not the width.
        if let Some(held) = self.held_m {
            let held = held.min(is_m - PRESS_M);
            self.held_m = Some(held);
            return held;
        }
        let step = CLOSE_MPS / TIMESTEP_HZ as f32;
        self.told_m -= step;
        let behind = is_m > self.told_m + 0.004;
        self.stopped = if behind && self.was_m - is_m < step / 4.0 {
            self.stopped + 1
        } else {
            0
        };
        self.was_m = is_m;
        if self.stopped >= STOPPED || self.told_m < 0.0 {
            self.held_m = Some(is_m - PRESS_M);
        }
        self.held_m.unwrap_or(self.told_m)
    }

    pub fn holds(&self) -> bool {
        self.held_m.is_some()
    }
}

/// One warehouse of the lane.
#[derive(Clone)]
struct Job {
    /// The station's frame in the world.
    frame: Transform,
    parcel: Entity,
    /// The middle of what it carries in that thing's own frame, and half its size: deep, high and across the jaws.
    middle: Vec3,
    half: Vec3,
    /// Where its middle is at first, and where it should end, in the world.
    from: Vec3,
    to: Vec3,
    /// How far into its station it stands at first.
    from_m: f32,
    /// The frame of the station where it is put down, and how far into that.
    place: Transform,
    place_m: f32,
}

impl Job {
    /// How far the thing is from where it should end.
    fn off(&self, world: &World) -> Vec3 {
        let parcel = world.get::<Transform>(self.parcel);
        parcel.map_or(Vec3::NAN, |p| p.transform_point(self.middle) - self.to)
    }

    fn placed(&self, world: &World) -> bool {
        let off = self.off(world);
        let on = -self.half.y - 0.005 < off.y && off.y < 0.01;
        off.with_y(0.0).length() < 0.05 && on
    }
}

/// The jobs of the warehouses of a lane, one after the other.
#[derive(Resource)]
pub struct Carrier {
    jobs: Vec<Job>,
    now: usize,
    pub step: Step,
    grip: Option<Grip>,
    since_s: f32,
    now_s: f32,
    pitch: f32,
}

/// What it measures: itself, its left hand and the parcel.
struct Seen {
    trunk: Vec3,
    ahead: Vec3,
    hand: Vec3,
    parcel: Vec3,
}

impl Seen {
    fn left(&self) -> Vec3 {
        Vec3::Y.cross(self.ahead)
    }

    /// How far to turn left to face along `way`.
    fn turn_to(&self, way: Vec3) -> f32 {
        let (a, d) = (self.ahead, way);
        f32::atan2(a.z * d.x - a.x * d.z, a.dot(d))
    }

    /// Speeds that bring the trunk to `to`, facing `way` there: it walks up to a place, and steps the rest.
    fn walk_to(&self, to: Vec3, way: Vec3, mps: f32) -> [f32; 3] {
        let off = (to - self.trunk).with_y(0.0);
        if off.length() > 0.35 {
            let turn = self.turn_to(off.normalize());
            let ahead = mps.min(off.length()) * turn.cos().max(0.0);
            return [ahead, -(1.5 * turn).clamp(-TURN, TURN), 0.0];
        }
        let turn = self.turn_to(way);
        [
            (1.5 * off.dot(self.ahead)).clamp(-0.2, 0.2),
            -(1.5 * turn).clamp(-0.5, 0.5),
            -(1.5 * off.dot(self.left())).clamp(-0.15, 0.15),
        ]
    }

    /// Speeds that bring `what` over `to`, about facing `way`, how far it is, and how far to the left. It walks no
    /// slower than it can and steps aside badly, so it turns a little to get in line.
    fn bring(&self, what: Vec3, to: Vec3, way: Vec3) -> ([f32; 3], f32, f32) {
        let off = (to - what).with_y(0.0);
        let (to_go, aside) = (off.dot(self.ahead), off.dot(self.left()));
        let turn = self.turn_to(way) + (2.5 * aside).clamp(-0.35, 0.35);
        let speeds = [
            (1.5 * to_go).clamp(SLOWEST_MPS, 0.2),
            -(1.5 * turn).clamp(-0.4, 0.4),
            -(2.0 * aside).clamp(-0.15, 0.15),
        ];
        (speeds, to_go, aside)
    }
}

impl Carrier {
    /// For a lane that was just spawned, if it has a warehouse.
    pub fn begin(world: &mut World, lane: &Arena, course: &Course) -> Option<Self> {
        let mut trees = world.query::<(Entity, &BodyTree)>();
        let parcels = trees.iter(world).filter(|(_, tree)| tree.0.name == PARCEL);
        let parcels: Vec<(Entity, &BodyTree)> = parcels.collect();
        let mut jobs = Vec::new();
        let name = |at: usize| crate::arenas::KINDS[lane.stations[at].0.kind].name;
        // As `Arena::of` seeds its stations.
        let layout = |at: usize| Layout::new(course.seed + 7919 * at as u64, lane.level);
        for at in 0..lane.stations.len() {
            if name(at) != WAREHOUSE && name(at) != PICKUP {
                continue;
            }
            let frame = lane.frame(lane.stations[at].1);
            let near = frame.transform_point(layout(at).parcel);
            let far = |tree: &BodyTree| tree.0.pose.translation.distance(near);
            let nearest = parcels.iter().min_by(|a, b| far(a.1).total_cmp(&far(b.1)));
            let (parcel, tree) = *nearest?;
            let (low, high) = match &tree.0.geoms.first()?.shape {
                Shape::Mesh(mesh) => mesh.bounds(),
                Shape::Box(size) => (-*size / 2.0, *size / 2.0),
                _ => return None,
            };
            let (middle, half) = ((low + high) / 2.0, (high - low) / 2.0);
            // A pickup puts down at the next dropoff: without one the parcel stays.
            let (place, to, top) = if name(at) == WAREHOUSE {
                (frame, layout(at).place, layout(at).tops[1])
            } else {
                let Some(next) = (at + 1..lane.stations.len()).find(|i| name(*i) == DROPOFF) else {
                    continue;
                };
                let there = layout(next);
                (
                    lane.frame(lane.stations[next].1),
                    there.alone,
                    there.tops[1],
                )
            };
            jobs.push(Job {
                // Its entity has no place before the first step.
                from: tree.0.pose.transform_point(middle),
                to: place.transform_point(to.with_y(top + half.y)),
                from_m: -layout(at).parcel.z,
                frame,
                parcel,
                middle,
                half,
                place,
                place_m: -to.z,
            });
        }
        (!jobs.is_empty()).then_some(Self {
            jobs,
            now: 0,
            step: Step::Come,
            grip: None,
            since_s: 0.0,
            now_s: 0.0,
            pitch: -0.1,
        })
    }

    /// Whether a thing is in its hand or about to be, or the arm not yet back at its side.
    pub fn holds(&self) -> bool {
        !matches!(self.step, Step::Come | Step::Done | Step::GaveUp)
    }

    /// How many things it has to carry.
    pub fn jobs(&self) -> usize {
        self.jobs.len()
    }

    fn go(&mut self, step: Step) {
        self.step = step;
        self.since_s = self.now_s;
    }

    /// Whether it is at the tables, where it also stands and walks back.
    pub fn busy(&self) -> bool {
        !matches!(
            self.step,
            Step::Come | Step::Carry | Step::Done | Step::GaveUp
        )
    }

    /// Whether every thing is on its second table within 5 cm of its mark, let go of. It may have fallen over.
    pub fn placed(&self, world: &World) -> bool {
        self.step == Step::Done && self.jobs.iter().all(|job| job.placed(world))
    }

    /// The step it is at, and for each thing how far it is from where it should end: to the right, up and back
    /// (m). It stands if it is no lower than 1 cm.
    pub fn report(&self, world: &World) -> String {
        let mut report = format!("{:?}", self.step);
        for job in &self.jobs {
            let off = job.place.rotation.inverse() * job.off(world);
            report += &format!(" {:.3} {:.3} {:.3}", off.x, off.y, off.z);
        }
        report
    }

    fn see(&self, world: &World, robot: Entity) -> Option<Seen> {
        let job = &self.jobs[self.now];
        let trunk = world.get::<Transform>(robot)?;
        let hands = world.get::<Brain>(robot)?.hands()?;
        Some(Seen {
            trunk: trunk.translation,
            ahead: (trunk.rotation * Vec3::NEG_Z).with_y(0.0).normalize(),
            hand: hands.places(world, robot)?[0],
            parcel: world
                .get::<Transform>(job.parcel)?
                .transform_point(job.middle),
        })
    }

    /// What to tell the robot now. `walk` is what following the lane asks: ahead (m/s), turning right (rad/s) and
    /// to the right (m/s). Call it once for each step of the simulation.
    pub fn orders(&mut self, world: &World, robot: Entity, walk: [f32; 3]) -> Orders {
        let lane = Orders {
            speeds: walk,
            head: [0.0, HEAD],
            ..default()
        };
        self.now_s += 1.0 / TIMESTEP_HZ as f32;
        let (Some(seen), Some(brain)) = (self.see(world, robot), world.get::<Brain>(robot)) else {
            return lane;
        };
        let Some(hands) = brain.hands() else {
            return lane;
        };
        let job = self.jobs[self.now].clone();
        let (from, to) = (job.from, job.to);
        // Each table faces the middle of the lane.
        let to_first = job.frame.rotation * Vec3::NEG_X;
        let to_second = job.place.rotation * Vec3::X;
        let stand = |thing: Vec3, way: Vec3, back: f32| {
            let left = Vec3::Y.cross(way);
            (thing - way * (HAND_M.x + back) - left * HAND_M.y).with_y(0.0)
        };
        let here_s = self.now_s - self.since_s;
        let into = |frame: Transform| {
            -frame
                .compute_affine()
                .inverse()
                .transform_point3(seen.trunk)
                .z
        };
        let (along, along_to) = (into(job.frame), into(job.place));
        let open = 2.0 * job.half.z + OPEN_M;
        // From the grip to the release the jaw presses, gently.
        let holding = !matches!(
            self.step,
            Step::Come
                | Step::ToParcel
                | Step::Reach
                | Step::Again
                | Step::Release
                | Step::Leave
                | Step::Turn
                | Step::Home
        );
        let circuit = world.get::<Circuit>(robot);
        let reading = circuit
            .and_then(|c| hands.gripper_joints(c))
            .map(|j| j[0].angle_rad);
        let squeeze = match (holding, reading) {
            (true, Some(angle)) => {
                let grip = self.grip.get_or_insert(Grip::new(open));
                grip.close(hands.width_m(0, angle))
            }
            _ => {
                self.grip = None;
                open
            }
        };
        let gripped = self.grip.is_some_and(|grip| grip.holds());

        // What the hand holds or is about to: its own height before it grips, the parcel's after.
        let (mut speeds, jaw, height) = match self.step {
            Step::Come => {
                if along > job.from_m - 1.0 {
                    self.go(Step::ToParcel);
                }
                return lane;
            }
            // On to the next warehouse.
            Step::Done if self.now + 1 < self.jobs.len() => {
                self.now += 1;
                self.go(Step::Come);
                return lane;
            }
            Step::Done | Step::GaveUp => return lane,
            Step::Home => {
                if here_s > HOME_S {
                    self.go(Step::Done);
                }
                return Orders {
                    speeds: [0.0; 3],
                    ..lane
                };
            }
            Step::ToParcel => {
                let to = stand(from, to_first, BEFORE_M);
                let speeds = seen.walk_to(to, to_first, CARRY_MPS);
                let there = (to - seen.trunk).with_y(0.0).length() < 0.05;
                if there && seen.turn_to(to_first).abs() < 0.1 {
                    self.go(Step::Reach);
                }
                (speeds, open, from.y - seen.hand.y)
            }
            Step::Reach => {
                let (speeds, to_go, aside) = seen.bring(seen.hand, seen.parcel, to_first);
                if to_go < STOPS_M {
                    let beside = aside.abs() > OPEN_M / 2.0 - 0.01;
                    self.go(if beside { Step::Again } else { Step::Grip });
                }
                (speeds, open, seen.parcel.y - seen.hand.y)
            }
            // It came up beside the parcel: back, and up to it once more.
            Step::Again => {
                if here_s > 2.0 {
                    self.go(Step::ToParcel);
                }
                ([-0.2, 0.0, 0.0], open, from.y - seen.hand.y)
            }
            Step::Grip => {
                if (gripped && here_s > 1.4) || here_s > 3.0 {
                    self.go(Step::Lift);
                }
                ([0.0; 3], squeeze, 0.0)
            }
            Step::Lift => {
                if here_s > 1.0 {
                    self.go(Step::Away);
                }
                ([0.0; 3], squeeze, from.y + LIFT_M - seen.parcel.y)
            }
            Step::Away => {
                if here_s > 2.0 {
                    self.go(Step::Face);
                }
                let turn = seen.turn_to(to_first);
                let speeds = [-0.2, -(1.5 * turn).clamp(-0.3, 0.3), 0.0];
                (speeds, squeeze, from.y + LIFT_M - seen.parcel.y)
            }
            Step::Carry => {
                if along_to > job.place_m - 0.9 {
                    self.go(Step::ToPlace);
                }
                let slower = (CARRY_MPS / walk[0].abs().max(CARRY_MPS)).min(1.0);
                let speeds = [walk[0] * slower, walk[1], walk[2].clamp(-0.1, 0.1)];
                (speeds, squeeze, to.y + OVER_M - seen.parcel.y)
            }
            Step::ToPlace => {
                let at = stand(to, to_second, BEFORE_M);
                let speeds = seen.walk_to(at, to_second, CARRY_MPS);
                let there = (at - seen.trunk).with_y(0.0).length() < 0.05;
                if there && seen.turn_to(to_second).abs() < 0.1 {
                    self.go(Step::Over);
                }
                (speeds, squeeze, to.y + OVER_M - seen.parcel.y)
            }
            Step::Over => {
                let (speeds, to_go, _) = seen.bring(seen.parcel, to, to_second);
                if to_go < STOPS_M {
                    self.go(Step::Lower);
                }
                (speeds, squeeze, to.y + OVER_M - seen.parcel.y)
            }
            Step::Lower => {
                let over = seen.parcel.y - to.y;
                if over < 0.006 || here_s > 1.5 {
                    self.go(Step::Release);
                }
                ([0.0; 3], squeeze, 0.002 - over)
            }
            Step::Release => {
                if here_s > 0.8 {
                    self.go(Step::Leave);
                }
                ([0.0; 3], WIDE_M, 0.0)
            }
            Step::Leave => {
                if here_s > 2.0 {
                    self.go(Step::Turn);
                }
                ([-0.2, 0.0, 0.0], WIDE_M, 0.0)
            }
            // Back to the way of the lane before it follows that again.
            Step::Face | Step::Turn => {
                let held = self.step == Step::Face;
                let frame = if held { job.frame } else { job.place };
                let turn = seen.turn_to(frame.rotation * Vec3::NEG_Z);
                if turn.abs() < 0.3 {
                    self.go(if held { Step::Carry } else { Step::Home });
                }
                let (jaw, height) = if held {
                    (squeeze, to.y + OVER_M - seen.parcel.y)
                } else {
                    (WIDE_M, 0.0)
                };
                ([0.0, -(1.5 * turn).clamp(-TURN, TURN), 0.0], jaw, height)
            }
        };
        // The way between the tables is as long as it is.
        if self.step != Step::Carry && self.now_s - self.since_s > PATIENCE_S {
            self.go(Step::GaveUp);
        }
        // While it only holds the arm still, it stands.
        if matches!(self.step, Step::Grip | Step::Release) {
            speeds = [0.0; 3];
        }
        let raise = RAISE * height.clamp(-0.1, 0.1) / TIMESTEP_HZ as f32;
        self.pitch = (self.pitch - raise).clamp(*PITCH.start(), *PITCH.end());
        let mut arms = hands.arm_start_rad.clone();
        (arms[0], arms[3], arms[4]) = (self.pitch, ELBOW[0], ELBOW[1]);
        Orders {
            speeds,
            grippers_m: [jaw, 0.0],
            arms_rad: Some(arms),
            ..lane
        }
    }
}
