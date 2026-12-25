//! The exam: arenas × levels × seeds × networks without a window, several at once, one record for each try.

use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevy::prelude::*;
use engine::prelude::*;
use objects::{Objects, default_folder};
use robots_gym::{Brain, Legs, Orders};

use super::picture::{Drawing, Solid, sheet};
use super::{Arena, KINDS, LANE_M};
use crate::carry::{Carrier, Shelf};
use crate::conductor::{CONDUCTOR, Falls, Handover, MOST_UPS, Unstick};
use crate::tasks::{Told, Watch};
use crate::{Course, HEAD, Lane, Networks, begin, choose, feet, follow, humanoid};

/// Farther than this from the path, it has left the lane.
const OFF_M: f32 = LANE_M / 2.0 + 0.3;
/// A foot lower than this where the bare floor is out of bounds has stepped off. The practice has the same.
const FOOT_M: f32 = 0.06;

#[derive(Clone, Debug)]
pub struct Try {
    /// One station, several joined by `+`, or `playground`.
    pub arena: String,
    pub level: f32,
    pub seed: u64,
    pub network: String,
}

#[derive(Clone, Debug)]
pub struct Record {
    pub of: Try,
    /// Behind the last station, without a fall and without leaving the lane or stepping where it may not.
    pub passed: bool,
    pub fell: bool,
    /// Where it first fell: how far along the lane (m), at which station and how far into that.
    pub fell_m: f32,
    pub fell_at: &'static str,
    pub fell_in_m: f32,
    /// The conductor goes on after a fall: how often it stood again, and whether it then got behind the last
    /// station. A fall still isn't `passed`.
    pub got_up: u32,
    pub finished: bool,
    /// It left the lane, or stood on the floor where that is out of bounds.
    pub off: bool,
    pub time_s: f32,
    /// The farthest that it got along the lane, and where the last station ends.
    pub far_m: f32,
    pub course_m: f32,
    /// The station at which it ended.
    pub at: &'static str,
    pub hottest_c: f32,
    pub hottest: String,
    /// It pushed against something, stepped back twice and then stood.
    pub stuck: bool,
    /// At a warehouse: the step of its job at the end, and how far the thing is from its place (m).
    pub job: String,
    /// Of each thing to carry, as [`Watch::json`] has it, and of all of them: every one lifted, every one
    /// gripped, any dropped, and the farthest that one ended from its mark (m).
    pub things: String,
    /// What happened, as [`Watch::story_json`] has it.
    pub story: String,
    /// In a few words how it went, as [`Watch::verdicts`] has it.
    pub verdict: String,
    pub lifted: bool,
    pub gripped: bool,
    pub dropped: bool,
    pub off_m: f32,
    pub broken: Vec<Break>,
    /// The part that came nearest to what breaks or burns it, and how near: 1 is there.
    pub most_loaded: (String, f32),
}

/// A part that broke. The robot goes on as before: damage changes nothing unless `DamageEffects` is on.
#[derive(Clone, Debug)]
pub struct Break {
    pub part: String,
    pub time_s: f32,
    /// What did most of the damage.
    pub cause: Cause,
    /// How much of it came in the step in which it broke: 1 is one load over its strength, not wear.
    pub last: f32,
    pub station: &'static str,
}

impl Record {
    pub fn json(&self) -> String {
        let broken = self.broken.iter().map(|b| {
            format!(
                r#"{{"part":"{}","time":{:.2},"cause":"{:?}","last":{:.3},"station":"{}"}}"#,
                b.part, b.time_s, b.cause, b.last, b.station
            )
        });
        let broken: Vec<String> = broken.collect();
        format!(
            r#"{{"arena":"{}","level":{},"seed":{},"network":"{}","passed":{},"fell":{},"fell_m":{:.2},"fell_at":"{}","fell_in_m":{:.2},"got_up":{},"finished":{},"off":{},"time":{:.2},"far":{:.2},"course":{:.2},"at":"{}","stuck":{},"job":"{}","lifted":{},"gripped":{},"dropped":{},"off_m":{:.3},"things":[{}],"story":[{}],"verdict":"{}","hottest_c":{:.1},"hottest":"{}","most_loaded":"{}","load":{:.2},"broken":[{}]}}"#,
            self.of.arena,
            self.of.level,
            self.of.seed,
            self.of.network,
            self.passed,
            self.fell,
            self.fell_m,
            self.fell_at,
            self.fell_in_m,
            self.got_up,
            self.finished,
            self.off,
            self.time_s,
            self.far_m,
            self.course_m,
            self.at,
            self.stuck,
            self.job,
            self.lifted,
            self.gripped,
            self.dropped,
            self.off_m,
            self.things,
            self.story,
            self.verdict,
            self.hottest_c,
            self.hottest,
            self.most_loaded.0,
            self.most_loaded.1,
            broken.join(","),
        )
    }
}

/// Every arena alone, and the playground.
pub fn all() -> Vec<String> {
    let mut all: Vec<String> = KINDS.iter().map(|k| k.name.to_string()).collect();
    all.push("playground".into());
    all
}

/// One try in a world that may have had others. `networks` is the folder with the `.bin` files of the example.
fn one(app: &mut App, of: &Try, mps: f32, mut film: Option<&mut Film>) -> Result<Record, String> {
    let world = app.world_mut();
    world.insert_resource(Course {
        seed: of.seed,
        level: of.level,
        arenas: of.arena.split('+').map(String::from).collect(),
    });
    world.resource_mut::<Networks>().pick(&of.network);
    let robot = begin(world)?;
    // It is at its start from the first step on.
    app.update();
    let world = app.world_mut();
    let lane = world.resource::<Lane>().0.clone();
    let (last, from) = lane.stations.last().expect("an arena has stations");
    let course_m = from + last.length_m + 0.5;
    // Picking up and putting down take their time.
    let whole = matches!(world.resource::<Networks>().legs(), Legs::Whole(_));
    let jobs = match world.get_resource::<Watch>() {
        Some(watch) if whole => watch.tasks.len(),
        _ => world.get_resource::<Carrier>().map_or(0, Carrier::jobs),
    };
    let job_s = 60.0 * jobs as f32;
    // A network for the whole body is done when the things lie in their places, wherever it then stands.
    let hauls = whole && jobs > 0;
    let goes_on = of.network == CONDUCTOR || whole;
    let up_s = if goes_on { 15.0 * MOST_UPS as f32 } else { 0.0 };
    let steps = ((10.0 + job_s + up_s + 3.0 * course_m / mps) * TIMESTEP_HZ as f32) as usize;
    let mut falls = Falls::default();
    let mut record = Record {
        of: of.clone(),
        passed: false,
        fell: false,
        fell_m: 0.0,
        fell_at: "",
        fell_in_m: 0.0,
        got_up: 0,
        finished: false,
        off: false,
        time_s: 0.0,
        far_m: 0.0,
        course_m,
        at: "",
        hottest_c: 0.0,
        hottest: String::new(),
        stuck: false,
        job: String::new(),
        things: String::new(),
        story: String::new(),
        verdict: String::new(),
        lifted: false,
        gripped: false,
        dropped: false,
        off_m: 0.0,
        broken: Vec::new(),
        most_loaded: (String::new(), 0.0),
    };
    let mut damage: Vec<f64> = Vec::new();
    let (mut used, mut unstick) = (None, Unstick::default());
    let mut handover = Handover::default();
    for step in 0..steps {
        let world = app.world_mut();
        let at = *world.get::<Transform>(robot).expect("the robot");
        let (along, aside) = lane.along_aside(at.translation.xz());
        let (legs, share) = world.resource::<Networks>().plan(&lane, along, mps);
        // With a thing in its hand only the walk bears it, whatever the station.
        let holds = world.get_resource::<Carrier>().is_some_and(Carrier::holds);
        let legs = if unstick.backs() || holds {
            Legs::Walk
        } else {
            legs.clone()
        };
        let (legs, stands) = handover.legs(used.as_ref(), &legs, holds, 1.0 / TIMESTEP_HZ as f32);
        if used.as_ref() != Some(&legs) {
            choose(world, robot, &legs)?;
            used = Some(legs.clone());
        }
        if let Some(mut watch) = world.remove_resource::<Watch>() {
            watch.see(world, robot);
            world.insert_resource(watch);
        }
        let brain = world.get::<Brain>(robot).expect("its brain");
        let down = falls.see(brain.mode(), 1.0 / TIMESTEP_HZ as f32);
        if falls.fell && !record.fell {
            let (station, from) = lane.station_at(along);
            (record.fell_m, record.fell_in_m) = (along, along - from);
            record.fell_at = KINDS[station.kind].name;
        }
        (record.fell, record.got_up) = (falls.fell, falls.ups);
        let stepped_off = feet(world, robot)
            .iter()
            .any(|foot| foot.y < FOOT_M && lane.void_at(lane.along_aside(foot.xz()).0));
        record.off = stepped_off || (aside - lane.path_at(along).0).abs() > OFF_M;
        record.far_m = record.far_m.max(along);
        record.time_s = step as f32 / TIMESTEP_HZ as f32;
        if let Some(film) = film.as_mut().filter(|film| step % film.every == 0) {
            let thing = world.get_resource::<Watch>().and_then(|w| w.focus(world));
            film.moments.push(Moment {
                time_s: record.time_s,
                trunk: at.translation,
                focus: thing.unwrap_or(at.translation),
                shapes: crate::shapes(world),
            });
        }
        let circuit = world.get::<Circuit>(robot).expect("its circuit");
        if let Some(film) = film.as_mut() {
            film.joints.push(moment(circuit, record.time_s));
        }
        let items = &circuit.health.items;
        damage.resize(items.len(), 0.0);
        for (item, before) in items.iter().zip(&mut damage) {
            // Motors only: they have a winding.
            if item.winding_c.is_some_and(|c| c > record.hottest_c) {
                (record.hottest_c, record.hottest) = (item.hottest_c(), item.name.clone());
            }
            let now: f64 = item.damage.iter().sum();
            if now >= 1.0 && *before < 1.0 {
                let most = |a: &&Cause, b: &&Cause| {
                    item.damage[**a as usize].total_cmp(&item.damage[**b as usize])
                };
                record.broken.push(Break {
                    part: item.name.clone(),
                    time_s: record.time_s,
                    cause: *Cause::ALL.iter().max_by(most).expect("there are causes"),
                    last: (now - *before) as f32,
                    station: KINDS[lane.station_at(along).0.kind].name,
                });
            }
            *before = now;
        }
        // With something to carry, only if that lies where it should.
        let carrier = world.get_resource::<Carrier>();
        let watch = world.get_resource::<Watch>();
        let carried = match carrier {
            Some(carrier) => carrier.placed(world),
            None => watch.is_none_or(Watch::placed),
        };
        let busy = carrier.is_some_and(Carrier::busy);
        record.finished = (hauls || along >= course_m) && carried;
        record.passed = record.finished && !record.fell;
        let over = !hauls && along >= course_m && !carried;
        let lost = record.fell && (!goes_on || falls.lost());
        if record.finished || lost || record.off || record.stuck || over {
            break;
        }
        let mut walk = follow(&lane, &at, share * mps);
        if stands {
            walk = [0.0; 3];
        }
        if down {
            (walk, unstick) = ([0.0; 3], Unstick::default());
        } else if !busy && !whole {
            // At its job it stands where it must.
            walk = unstick.speeds(walk, along, 1.0 / TIMESTEP_HZ as f32);
            record.stuck = unstick.gave_up();
        }
        let orders = match world.remove_resource::<Carrier>() {
            Some(mut carrier) => {
                let orders = carrier.orders(world, robot, walk);
                world.insert_resource(carrier);
                orders
            }
            None => Orders {
                speeds: walk,
                head: [0.0, HEAD],
                ..default()
            },
        };
        let goal = match world.remove_resource::<Watch>() {
            Some(mut watch) => {
                let goal = watch.goal(world, robot).filter(|_| whole);
                world.insert_resource(watch);
                goal
            }
            None => None,
        };
        let orders = Orders { goal, ..orders };
        let brain = world.get::<Brain>(robot).expect("its brain");
        let command = brain.orders(&legs, &orders);
        let mut circuit = world.get_mut::<Circuit>(robot).expect("its circuit");
        circuit.send_command(command);
        app.update();
    }
    let world = app.world();
    let carrier = world.get_resource::<Carrier>();
    record.job = carrier.map_or_else(default, |c| c.report(world));
    if let Some(watch) = world.get_resource::<Watch>() {
        let tasks = &watch.tasks;
        record.things = watch.json(world);
        record.story = watch.story_json();
        if let Some(film) = film {
            film.story = watch.story.clone();
        }
        record.verdict = watch.verdicts(world).join("; ");
        record.lifted = tasks.iter().all(|task| task.lifted);
        record.gripped = tasks.iter().all(|task| task.gripped);
        record.dropped = tasks.iter().any(|task| task.dropped);
        record.off_m = tasks.iter().map(|t| t.off_m(world)).fold(0.0, f32::max);
    }
    let health = &world.get::<Circuit>(robot).expect("its circuit").health;
    let most = health.items.iter().max_by(|a, b| a.load.total_cmp(&b.load));
    record.most_loaded = most.map_or_else(default, |i| (i.name.clone(), i.load));
    let far = record.far_m.min(lane.length_m);
    record.at = KINDS[lane.station_at(far).0.kind].name;
    Ok(record)
}

/// Steps between two pictures of a replay: 15 a second.
const FILM_EVERY: usize = 4;

/// A moment of a try, in the world: where the trunk is, what to look at closely (the thing that it is to carry
/// now, or else its trunk), and every shape that moves.
pub(super) struct Moment {
    pub time_s: f32,
    pub trunk: Vec3,
    pub focus: Vec3,
    pub shapes: Vec<Solid>,
}

/// A try as it went: a moment every `every` steps, what its joints did at each step, and its story.
pub(super) struct Film {
    pub every: usize,
    pub moments: Vec<Moment>,
    pub joints: Vec<String>,
    pub story: Vec<(f32, String)>,
}

/// One try as the exam counts it, with its film and the arena to draw it in.
pub(super) fn filmed(
    of: &Try,
    networks: &Path,
    mps: f32,
    told: Told,
    every: usize,
) -> Result<(Record, Film, Drawing), String> {
    let mut app = headless_app(0);
    app.insert_resource(Networks::find(networks))
        .insert_resource(told)
        .insert_resource(humanoid()?);
    app.finish();
    app.cleanup();
    let mut film = Film {
        every,
        moments: Vec::new(),
        joints: Vec::new(),
        story: Vec::new(),
    };
    let record = one(&mut app, of, mps, Some(&mut film))?;
    let names: Vec<String> = of.arena.split('+').map(String::from).collect();
    let drawing = Drawing::of(&Arena::new(&names, of.seed, of.level)?, false);
    Ok((record, film, drawing))
}

/// A line of JSON: the computer's last command with when it was made and how long it took, and every joint's
/// measured angle and speed and its motor's torque, by the names of its drive and motor.
fn moment(circuit: &Circuit, time_s: f32) -> String {
    let name = |part: &usize| &circuit.netlist.parts[*part].0;
    let list = |values: &[f32]| {
        let values: Vec<String> = values.iter().map(|v| format!("{v:.4}")).collect();
        values.join(",")
    };
    let state = &circuit.state;
    let computers = state.computers.values().filter_map(|c| {
        let (command, made) = c.command.as_ref()?;
        let numbers = list(command);
        Some(format!(
            r#""command":[{numbers}],"made":{made:.4},"latency":{:.4}"#,
            c.latency_s
        ))
    });
    let joints = state.joints.iter().map(|(part, j)| {
        let numbers = list(&[j.angle_rad, j.velocity_rad_s]);
        format!(r#""{}":[{numbers}]"#, name(part))
    });
    let motors = state
        .motors
        .iter()
        .map(|(part, m)| format!(r#""{}":{:.4}"#, name(part), m.torque_nm));
    let ages = state
        .command_age_s
        .iter()
        .map(|(part, age)| format!(r#""{}":{age:.4}"#, name(part)));
    let (joints, motors, ages): (Vec<_>, Vec<_>, Vec<_>) =
        (joints.collect(), motors.collect(), ages.collect());
    let computers: Vec<_> = computers.collect();
    format!(
        r#"{{"time":{time_s:.4},{},"joints":{{{}}},"torques":{{{}}},"ages":{{{}}}}}"#,
        computers.join(","),
        joints.join(","),
        motors.join(","),
        ages.join(",")
    )
}

/// One try again, drawn from the side with the robot as it really is: a film if `file` ends in `.mp4` (needs
/// ffmpeg), what its joints do at every step if in `.jsonl`, else the last 12 pictures before its end, 0.13 s
/// apart, on one sheet.
pub fn replay(
    of: &Try,
    networks: &Path,
    mps: f32,
    told: Told,
    file: &Path,
) -> Result<Record, String> {
    const VIEW_M: f32 = 1.8;
    let (record, film, drawing) = filmed(of, networks, mps, told, FILM_EVERY)?;
    let draw = |moment: &Moment| {
        let along = -drawing.back.transform_point(moment.trunk).z;
        drawing.view(
            along - VIEW_M / 2.0,
            VIEW_M,
            2.0,
            &drawing.inside(&moment.shapes),
        )
    };
    let wrong = |e: String| format!("{}: {e}", file.display());
    let (film, joints) = (film.moments, film.joints);
    if file.extension().is_some_and(|e| e == "jsonl") {
        std::fs::write(file, joints.join("\n")).map_err(|e| wrong(e.to_string()))?;
        return Ok(record);
    }
    if file.extension().is_some_and(|e| e == "mp4") {
        let folder = file.with_extension("frames");
        std::fs::create_dir_all(&folder).map_err(|e| wrong(e.to_string()))?;
        for (i, moment) in film.iter().enumerate() {
            let picture = folder.join(format!("{i:05}.png"));
            draw(moment)
                .save(picture)
                .map_err(|e| wrong(e.to_string()))?;
        }
        let rate = (TIMESTEP_HZ as usize / FILM_EVERY).to_string();
        let ffmpeg = std::process::Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-framerate", &rate, "-i"])
            .arg(folder.join("%05d.png"))
            .args([
                "-pix_fmt",
                "yuv420p",
                "-vf",
                "pad=ceil(iw/2)*2:ceil(ih/2)*2",
            ])
            .arg(file)
            .status();
        if !ffmpeg.map_err(|e| wrong(format!("ffmpeg: {e}")))?.success() {
            return Err(wrong("ffmpeg failed".into()));
        }
        std::fs::remove_dir_all(&folder).map_err(|e| wrong(e.to_string()))?;
    } else {
        let last: Vec<_> = film.iter().rev().step_by(2).take(12).collect();
        let pictures: Vec<_> = last.into_iter().rev().map(draw).collect();
        sheet(&pictures, 4)
            .save(file)
            .map_err(|e| wrong(e.to_string()))?;
    }
    Ok(record)
}

/// Numbers in and out of a network for the whole body of this robot.
pub fn whole_size(legged: &robots_gym::Legged) -> Result<(usize, usize), String> {
    let mut app = headless_app(0);
    app.finish();
    app.cleanup();
    let world = app.world_mut();
    let robot = legged.spawn(&mut world.commands(), Transform::IDENTITY);
    world.flush();
    let brain = world.get::<Brain>(robot).ok_or("it has no brain")?;
    Ok(brain.whole_size())
}

fn list(values: &[f32]) -> String {
    let values: Vec<String> = values.iter().map(|v| format!("{v:?}")).collect();
    format!("[{}]", values.join(","))
}

/// MuJoCo's frame, which the practice has: x as here, y ahead (−z here), z up. Quaternions are (w, x, y, z).
fn mj(v: Vec3) -> [f32; 3] {
    [v.x, -v.z, v.y]
}

/// A pose and how it moves, in MuJoCo's frame: where (3), turned (4), speed (3) and turning (3), both in the world.
fn moving(world: &World, body: Entity) -> String {
    let Some(at) = world.get::<Transform>(body) else {
        return "[]".into();
    };
    let speeds = world.resource::<Physics>().body_velocity(body);
    let (speed, turning) = speeds.unwrap_or_default();
    let mut all = mj(at.translation).to_vec();
    all.push(at.rotation.w);
    for v in [at.rotation.xyz(), speed, turning] {
        all.extend(mj(v));
    }
    list(&all)
}

/// What a `scene` of [`dump`] holds: every solid box that stands still, and every thing to carry with its mark.
fn scene(world: &mut World) -> String {
    let mut solids = world.query::<(&StaticGeom, &Transform, Option<&Name>)>();
    let solids = solids.iter(world).filter_map(|(solid, at, name)| {
        let Shape::Box(size) = solid.0.shape else {
            return None;
        };
        let (q, name) = (at.rotation, name.map_or("", Name::as_str));
        let turned = mj(q.xyz());
        Some(format!(
            r#"{{"name":"{name}","at":{},"turned":{},"half":{},"friction":{:?}}}"#,
            list(&mj(at.translation)),
            list(&[q.w, turned[0], turned[1], turned[2]]),
            list(&[size.x / 2.0, size.z / 2.0, size.y / 2.0]),
            solid.0.material.friction
        ))
    });
    let solids: Vec<String> = solids.collect();
    let lane = &world.resource::<Lane>().0;
    let things = lane.loads().into_iter().map(|(_, load, mark)| {
        format!(
            r#"{{"name":"{}","half":{},"kg":{:?},"friction":{:?},"mark":{}}}"#,
            load.name,
            list(&[load.half.x, load.half.z, load.half.y]),
            load.kg,
            load.friction,
            list(&mj(mark))
        )
    });
    let things: Vec<String> = things.collect();
    format!(
        "{{\"solids\":[\n{}],\n\"things\":[{}]}}",
        solids.join(",\n"),
        things.join(",")
    )
}

/// The first `ticks` decisions of a whole-body network in a try, as JSON, to compare with another program that
/// runs the same file or builds the same rows: `inputs` and `outputs` (how many), `rate_hz`, `joints` (each drive
/// with its `start` and `ends`, in the network's order) and `ticks`. Each tick has its `time`, where the thing and its place `really` are, whether it touches the thing (`held`), its `trunk` in the world (x, z and which way is ahead), where it has `reckoned` itself by its legs, everything that the
/// network got (`inputs`), what it answered within its most (`actions`) and the angle that each joint was then
/// told (`targets`; the jaws' go there no faster than their servos turn). `latency` is how long the robot's
/// computer takes from a decision to the command, in seconds. Numbers are written so that reading them gives the
/// same `f32`.
///
/// To set another simulator to the same try, in MuJoCo's frame (x as here, y ahead, z up): the `scene` has every
/// box that stands still (`solids`) and the `things` to carry, each with its `mark`; `frames` has every step of the
/// engine, `step_hz` a second, with the simulation's `time`, the `trunk` and the first `thing` (where, turned as
/// (w, x, y, z), speed and turning in the world) and what each drive measures of its joint (`angles`, `speeds`),
/// in the order of `joints`. `story` is what happened, as an exam tells it.
pub fn dump(of: &Try, networks: &Path, told: Told, ticks: usize) -> Result<String, String> {
    let mut app = headless_app(0);
    app.insert_resource(Networks::find(networks))
        .insert_resource(told)
        .insert_resource(humanoid()?);
    app.finish();
    app.cleanup();
    let world = app.world_mut();
    world.insert_resource(Course {
        seed: of.seed,
        level: of.level,
        arenas: of.arena.split('+').map(String::from).collect(),
    });
    world.resource_mut::<Networks>().pick(&of.network);
    let legs = world.resource::<Networks>().legs().clone();
    if !matches!(legs, Legs::Whole(_)) {
        return Err(format!("`{}` is no network for the whole body", of.network));
    }
    let robot = begin(world)?;
    let scene = scene(world);
    let brain = world.get::<Brain>(robot).expect("its brain");
    brain.keep_ticks(true);
    let drives = brain.whole_joints().iter();
    let drives: Vec<String> = drives.map(|(drive, ..)| drive.clone()).collect();
    let mut frames = Vec::new();
    let (mut kept, mut truths, mut truth) = (Vec::new(), Vec::new(), None);
    // At 25 decisions a second, and a little for the first picture.
    for _ in 0..ticks * 3 + TIMESTEP_HZ as usize {
        let world = app.world_mut();
        let goal = match world.remove_resource::<Watch>() {
            Some(mut watch) => {
                watch.see(world, robot);
                let goal = watch.goal(world, robot);
                truth = watch.truth(world, robot);
                world.insert_resource(watch);
                goal
            }
            None => None,
        };
        let brain = world.get::<Brain>(robot).expect("its brain");
        kept.extend(brain.ticks());
        let trunk = world.get::<Transform>(robot).expect("its trunk");
        let ahead = trunk.rotation * Vec3::NEG_Z;
        let stands = [trunk.translation.x, trunk.translation.z, ahead.x, ahead.z];
        let reckoned = brain
            .reckoned()
            .map_or([f32::NAN; 4], |(by_legs, _)| by_legs);
        truths.resize(kept.len(), (truth, stands, reckoned));
        let circuit = world.get::<Circuit>(robot).expect("its circuit");
        let measured = drives.iter().map(|drive| {
            let part = circuit.netlist.part(drive).map(|(part, _)| part);
            let joint = part.and_then(|part| circuit.state.joints.get(&part));
            joint.map_or([f32::NAN; 2], |j| [j.angle_rad, j.velocity_rad_s])
        });
        let (angles, speeds): (Vec<f32>, Vec<f32>) = measured.map(|[a, s]| (a, s)).unzip();
        let thing = world.get_resource::<Watch>().map(|w| w.tasks[0].thing);
        frames.push(format!(
            r#"{{"time":{:?},"trunk":{},"thing":{},"angles":{},"speeds":{}}}"#,
            world.resource::<Physics>().time_s(),
            moving(world, robot),
            thing.map_or("[]".into(), |thing| moving(world, thing)),
            list(&angles).replace("NaN", "null"),
            list(&speeds).replace("NaN", "null")
        ));
        let command = brain.orders(&legs, &Orders { goal, ..default() });
        let mut circuit = world.get_mut::<Circuit>(robot).expect("its circuit");
        circuit.send_command(command);
        if kept.len() >= ticks {
            break;
        }
        app.update();
    }
    kept.truncate(ticks);
    let world = app.world();
    let brain = world.get::<Brain>(robot).expect("its brain");
    let (inputs, outputs) = brain.whole_size();
    let joints = brain.whole_joints().iter().map(|(drive, start, ends)| {
        format!(
            r#"{{"drive":"{drive}","start":{start:?},"ends":{}}}"#,
            list(&[ends.0, ends.1])
        )
    });
    let circuit = world.get::<Circuit>(robot).expect("its circuit");
    let latency = circuit.state.computers.values().map(|c| c.latency_s);
    let latency = latency.fold(0.0, f32::max);
    let rows = kept.iter().zip(&truths).map(|(tick, (truth, stands, reckoned))| {
        let (really, held) = truth.map_or(("[]".to_string(), false), |(goal, held)| {
            (list(&[goal.thing_m, goal.place_m].concat()), held)
        });
        format!(
            r#"{{"time":{:?},"really":{really},"held":{held},"trunk":{},"reckoned":{},"inputs":{},"actions":{},"targets":{}}}"#,
            tick.time_s,
            list(stands),
            list(reckoned).replace("NaN", "null"),
            list(&tick.inputs),
            list(&tick.actions),
            list(&tick.targets)
        )
    });
    let story = world.get_resource::<Watch>().map(Watch::story_json);
    Ok(format!(
        "{{\"arena\":\"{}\",\"level\":{},\"seed\":{},\"inputs\":{inputs},\"outputs\":{outputs},\"rate_hz\":25,\"latency\":{latency:?},\"step_hz\":{TIMESTEP_HZ},\"physics_hz\":{},\"joints\":[{}],\"scene\":{scene},\"story\":[{}],\"ticks\":[\n{}],\"frames\":[\n{}]}}\n",
        of.arena,
        of.level,
        of.seed,
        world.resource::<Physics>().physics_hz,
        joints.collect::<Vec<_>>().join(","),
        story.unwrap_or_default(),
        rows.collect::<Vec<_>>().join(",\n"),
        frames.join(",\n")
    ))
}

/// Runs `tries` on `jobs` threads, each with a world of its own, and returns the records in their order.
pub fn exam(
    tries: &[Try],
    networks: &Path,
    mps: f32,
    told: Told,
    jobs: usize,
) -> Result<Vec<Record>, String> {
    let next = AtomicUsize::new(0);
    let records = Mutex::new(vec![None; tries.len()]);
    let failed = Mutex::new(None);
    std::thread::scope(|scope| {
        for _ in 0..jobs.clamp(1, tries.len().max(1)) {
            scope.spawn(|| {
                let run = || -> Result<(), String> {
                    let mut app = headless_app(0);
                    app.insert_resource(Networks::find(networks))
                        .insert_resource(told)
                        .insert_resource(humanoid()?);
                    if tries.iter().any(|of| of.arena.contains(':')) {
                        app.insert_resource(Shelf(Objects::load(&default_folder())?));
                    }
                    app.finish();
                    app.cleanup();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(of) = tries.get(i) else {
                            return Ok(());
                        };
                        let record = one(&mut app, of, mps, None)?;
                        eprintln!("{}", record.json());
                        records.lock().expect("no thread panics with it")[i] = Some(record);
                    }
                };
                if let Err(error) = run() {
                    *failed.lock().expect("no thread panics with it") = Some(error);
                    next.store(tries.len(), Ordering::Relaxed);
                }
            });
        }
    });
    if let Some(error) = failed.into_inner().expect("the threads are done") {
        return Err(error);
    }
    let records = records.into_inner().expect("the threads are done");
    Ok(records.into_iter().flatten().collect())
}

/// The records and, for each arena, level and network, how many passed.
pub fn report(records: &[Record]) -> String {
    let rows: Vec<String> = records.iter().map(Record::json).collect();
    let mut groups: Vec<(String, f32, String)> = Vec::new();
    for r in records {
        let group = (r.of.arena.clone(), r.of.level, r.of.network.clone());
        if !groups.contains(&group) {
            groups.push(group);
        }
    }
    let sums = groups.iter().map(|(arena, level, network)| {
        let mine = |r: &&Record| {
            r.of.arena == *arena && r.of.level == *level && r.of.network == *network
        };
        let mine: Vec<&Record> = records.iter().filter(mine).collect();
        let count = |what: fn(&Record) -> bool| mine.iter().filter(|r| what(r)).count();
        let share: f32 = mine.iter().map(|r| (r.far_m / r.course_m).clamp(0.0, 1.0)).sum();
        format!(
            r#"{{"arena":"{arena}","level":{level},"network":"{network}","tries":{},"passed":{},"fell":{},"off":{},"stuck":{},"lifted":{},"gripped":{},"dropped":{},"far_share":{:.3},"hottest_c":{:.1},"broken":{}}}"#,
            mine.len(),
            count(|r| r.passed),
            count(|r| r.fell),
            count(|r| r.off),
            count(|r| r.stuck),
            count(|r| r.lifted),
            count(|r| r.gripped),
            count(|r| r.dropped),
            share / mine.len() as f32,
            mine.iter().map(|r| r.hottest_c).fold(0.0, f32::max),
            count(|r| !r.broken.is_empty()),
        )
    });
    let sums: Vec<String> = sums.collect();
    format!(
        "{{\"summary\":[\n{}],\n\"tries\":[\n{}]}}\n",
        sums.join(",\n"),
        rows.join(",\n")
    )
}
