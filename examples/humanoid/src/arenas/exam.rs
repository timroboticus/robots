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
use crate::{Course, HEAD, Lane, Networks, begin, feet, follow, humanoid};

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
            r#"{{"arena":"{}","level":{},"seed":{},"network":"{}","passed":{},"fell":{},"fell_m":{:.2},"fell_at":"{}","fell_in_m":{:.2},"got_up":{},"finished":{},"off":{},"time":{:.2},"far":{:.2},"course":{:.2},"at":"{}","stuck":{},"job":"{}","hottest_c":{:.1},"hottest":"{}","most_loaded":"{}","load":{:.2},"broken":[{}]}}"#,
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
    let jobs = world.get_resource::<Carrier>().map_or(0, Carrier::jobs);
    let job_s = 60.0 * jobs as f32;
    let goes_on = of.network == CONDUCTOR;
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
        let brain = world.get::<Brain>(robot).expect("its brain");
        if used.as_ref() != Some(&legs) {
            brain.choose(&legs)?;
            used = Some(legs.clone());
        }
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
        if let Some((film, _)) = film.as_mut().filter(|_| step % FILM_EVERY == 0) {
            film.push((along, crate::shapes(world)));
        }
        let circuit = world.get::<Circuit>(robot).expect("its circuit");
        if let Some((_, joints)) = film.as_mut() {
            joints.push(moment(circuit, record.time_s));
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
        // With a parcel to carry, only if that lies where it should.
        let carrier = world.get_resource::<Carrier>();
        let carried = carrier.is_none_or(|c| c.placed(world));
        let busy = carrier.is_some_and(Carrier::busy);
        record.finished = along >= course_m && carried;
        record.passed = record.finished && !record.fell;
        let over = along >= course_m && !carried;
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
        } else if !busy {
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
        let brain = world.get::<Brain>(robot).expect("its brain");
        let command = brain.orders(&legs, &orders);
        let mut circuit = world.get_mut::<Circuit>(robot).expect("its circuit");
        circuit.send_command(command);
        app.update();
    }
    let world = app.world();
    let carrier = world.get_resource::<Carrier>();
    record.job = carrier.map_or_else(default, |c| c.report(world));
    let health = &world.get::<Circuit>(robot).expect("its circuit").health;
    let most = health.items.iter().max_by(|a, b| a.load.total_cmp(&b.load));
    record.most_loaded = most.map_or_else(default, |i| (i.name.clone(), i.load));
    let far = record.far_m.min(lane.length_m);
    record.at = KINDS[lane.station_at(far).0.kind].name;
    Ok(record)
}

/// Steps between two pictures of a replay: 15 a second.
const FILM_EVERY: usize = 4;
/// How far along the lane the robot is, and every shape that moves, in the world.
type Film = (Vec<(f32, Vec<Solid>)>, Vec<String>);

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
pub fn replay(of: &Try, networks: &Path, mps: f32, file: &Path) -> Result<Record, String> {
    const VIEW_M: f32 = 1.8;
    let mut app = headless_app(0);
    app.insert_resource(Networks::find(networks))
        .insert_resource(humanoid()?);
    app.finish();
    app.cleanup();
    let mut film = Film::default();
    let record = one(&mut app, of, mps, Some(&mut film))?;
    let names: Vec<String> = of.arena.split('+').map(String::from).collect();
    let drawing = Drawing::of(&Arena::new(&names, of.seed, of.level)?, false);
    let draw = |(along, shapes): &(f32, Vec<Solid>)| {
        let shapes: Vec<Solid> = shapes
            .iter()
            .map(|s| (drawing.back * s.0, s.1, s.2))
            .collect();
        drawing.view(along - VIEW_M / 2.0, VIEW_M, 2.0, &shapes)
    };
    let wrong = |e: String| format!("{}: {e}", file.display());
    let (film, joints) = film;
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

/// Runs `tries` on `jobs` threads, each with a world of its own, and returns the records in their order.
pub fn exam(tries: &[Try], networks: &Path, mps: f32, jobs: usize) -> Result<Vec<Record>, String> {
    let next = AtomicUsize::new(0);
    let records = Mutex::new(vec![None; tries.len()]);
    let failed = Mutex::new(None);
    std::thread::scope(|scope| {
        for _ in 0..jobs.clamp(1, tries.len().max(1)) {
            scope.spawn(|| {
                let run = || -> Result<(), String> {
                    let mut app = headless_app(0);
                    app.insert_resource(Networks::find(networks))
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
            r#"{{"arena":"{arena}","level":{level},"network":"{network}","tries":{},"passed":{},"fell":{},"off":{},"stuck":{},"far_share":{:.3},"hottest_c":{:.1},"broken":{}}}"#,
            mine.len(),
            count(|r| r.passed),
            count(|r| r.fell),
            count(|r| r.off),
            count(|r| r.stuck),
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
