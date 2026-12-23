//! The exam: arenas × levels × seeds × networks without a window, several at once, one record for each try.

use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevy::prelude::*;
use engine::prelude::*;
use robots_gym::{Brain, Mode, Orders};

use super::{KINDS, LANE_M};
use crate::carry::Carrier;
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
    /// It left the lane, or stood on the floor where that is out of bounds.
    pub off: bool,
    pub time_s: f32,
    /// The farthest that it got along the lane, and where the last station ends.
    pub far_m: f32,
    pub course_m: f32,
    /// The station at which it ended.
    pub at: &'static str,
    pub hottest_c: f32,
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
            r#"{{"arena":"{}","level":{},"seed":{},"network":"{}","passed":{},"fell":{},"off":{},"time":{:.2},"far":{:.2},"course":{:.2},"at":"{}","hottest_c":{:.1},"most_loaded":"{}","load":{:.2},"broken":[{}]}}"#,
            self.of.arena,
            self.of.level,
            self.of.seed,
            self.of.network,
            self.passed,
            self.fell,
            self.off,
            self.time_s,
            self.far_m,
            self.course_m,
            self.at,
            self.hottest_c,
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
fn one(app: &mut App, of: &Try, mps: f32) -> Result<Record, String> {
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
    let job_s = if world.contains_resource::<Carrier>() {
        60.0
    } else {
        0.0
    };
    let steps = ((10.0 + job_s + 3.0 * course_m / mps) * TIMESTEP_HZ as f32) as usize;
    let mut record = Record {
        of: of.clone(),
        passed: false,
        fell: false,
        off: false,
        time_s: 0.0,
        far_m: 0.0,
        course_m,
        at: "",
        hottest_c: 0.0,
        broken: Vec::new(),
        most_loaded: (String::new(), 0.0),
    };
    let mut damage: Vec<f64> = Vec::new();
    let mut used = None;
    for step in 0..steps {
        let world = app.world_mut();
        let at = *world.get::<Transform>(robot).expect("the robot");
        let (along, aside) = lane.along_aside(at.translation.xz());
        let (legs, share) = world.resource::<Networks>().plan(&lane, along, mps);
        let legs = legs.clone();
        let brain = world.get::<Brain>(robot).expect("its brain");
        if used.as_ref() != Some(&legs) {
            brain.choose(&legs)?;
            used = Some(legs.clone());
        }
        record.fell = matches!(brain.mode(), Mode::Fallen | Mode::GettingUp);
        let stepped_off = feet(world, robot)
            .iter()
            .any(|foot| foot.y < FOOT_M && lane.void_at(lane.along_aside(foot.xz()).0));
        record.off = stepped_off || (aside - lane.path_at(along).0).abs() > OFF_M;
        record.far_m = record.far_m.max(along);
        record.time_s = step as f32 / TIMESTEP_HZ as f32;
        let circuit = world.get_mut::<Circuit>(robot).expect("its circuit");
        let items = &circuit.health.items;
        damage.resize(items.len(), 0.0);
        for (item, before) in items.iter().zip(&mut damage) {
            record.hottest_c = record.hottest_c.max(item.hottest_c());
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
        let carried = world
            .get_resource::<Carrier>()
            .is_none_or(|c| c.placed(world));
        record.passed = along >= course_m && carried;
        let over = along >= course_m && !carried;
        if record.passed || record.fell || record.off || over {
            break;
        }
        let walk = follow(&lane, &at, share * mps);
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
        let command = world
            .get::<Brain>(robot)
            .expect("its brain")
            .orders(&legs, &orders);
        let mut circuit = world.get_mut::<Circuit>(robot).expect("its circuit");
        circuit.send_command(command);
        app.update();
    }
    let world = app.world();
    let health = &world.get::<Circuit>(robot).expect("its circuit").health;
    let most = health.items.iter().max_by(|a, b| a.load.total_cmp(&b.load));
    record.most_loaded = most.map_or_else(default, |i| (i.name.clone(), i.load));
    let far = record.far_m.min(lane.length_m);
    record.at = KINDS[lane.station_at(far).0.kind].name;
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
                    app.finish();
                    app.cleanup();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(of) = tries.get(i) else {
                            return Ok(());
                        };
                        let record = one(&mut app, of, mps)?;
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
            r#"{{"arena":"{arena}","level":{level},"network":"{network}","tries":{},"passed":{},"fell":{},"off":{},"far_share":{:.3},"hottest_c":{:.1},"broken":{}}}"#,
            mine.len(),
            count(|r| r.passed),
            count(|r| r.fell),
            count(|r| r.off),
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
