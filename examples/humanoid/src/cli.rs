//! What the program does without a window; `exam` (`src/bin/exam.rs`) and the window's program share it.
//! `--export FILE --seeds A..B`, `--exam FILE` (see `examine`), `--picture FILE.png` of the arena, `--replay
//! FILE.png|FILE.mp4 --arena NAME --level L --seeds SEED --network NAME` of one try, `--clip FOLDER` with the
//! same and `[--view side,hand,top] [--around WORDS|--from S --to S] [--frames N] [--film]` for pictures of its
//! moments, `--dump FILE.json` with the same and `--ticks N` for what a whole-body network got and answered,
//! `--tiny FILE.bin [--scale S]` for a whole-body network of one layer to try things with. All take
//! `[--networks FOLDER] [--speed M/S] [--goal once|near|seen|always]`.

use std::path::{Path, PathBuf};

use crate::arenas::clip::{Clip, clip};
use crate::arenas::export::export;
use crate::arenas::picture::picture;
use crate::arenas::{Arena, EXAM_SEEDS, exam};
use crate::tasks::Told;
use crate::{Course, humanoid, tiny_network};

pub fn arg(name: &str) -> Option<String> {
    std::env::args().skip_while(|a| a != name).nth(1)
}

pub fn number(name: &str, default: f32) -> f32 {
    arg(name).map_or(default, |s| {
        s.parse()
            .unwrap_or_else(|_| panic!("{name} needs a number"))
    })
}

pub fn or_exit<T>(result: Result<T, String>) -> T {
    result.unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    })
}

/// `--goal once` (the robot is told where the thing and its place are once, and reckons them from then on) or
/// `near` (and once more when it first comes within a metre of each) or `always` (at every step, from the
/// simulator's truth, each wrong by up to 10 cm) or `seen` (as `near`, and its camera says where the thing and
/// the mark are while it has them in view).
pub fn told() -> Told {
    match arg("--goal").as_deref() {
        None | Some("once") => Told::Once,
        Some("always") => Told::Always,
        Some("near") => Told::Near,
        Some("seen") => Told::Seen,
        Some(other) => or_exit(Err(format!("--goal {other}: once, near, seen or always"))),
    }
}

/// `A..B`, a number for one seed, or `default`.
pub fn seeds(default: std::ops::Range<u64>) -> std::ops::Range<u64> {
    let Some(seeds) = arg("--seeds") else {
        return default;
    };
    let number = |s: &str| s.parse::<u64>().expect("--seeds needs A..B");
    match seeds.split_once("..") {
        Some((from, to)) => number(from)..number(to),
        None => number(&seeds)..number(&seeds) + 1,
    }
}

/// `--exam FILE [--arena NAME,NAME|all] [--levels 0.5,1] [--seeds A..B] [--network NAME,NAME] [--jobs N]`: each
/// arena is tried alone; `a+b` is a lane of both.
fn examine(file: &str, networks: &Path) {
    let split = |name: &str, default: &str| -> Vec<String> {
        let list = arg(name).unwrap_or_else(|| default.into());
        list.split(',').map(String::from).collect()
    };
    let mut arenas = split("--arena", "all");
    if arenas == ["all"] {
        arenas = exam::all();
    }
    let seeds = seeds(EXAM_SEEDS..EXAM_SEEDS + 20);
    assert!(
        seeds.start >= EXAM_SEEDS,
        "exams have seeds from {EXAM_SEEDS}"
    );
    let mut tries = Vec::new();
    for network in split("--network", "agility") {
        for arena in &arenas {
            for level in split("--levels", "0.5,1") {
                let level = level.parse().expect("--levels needs numbers");
                tries.extend(seeds.clone().map(|seed| exam::Try {
                    arena: arena.clone(),
                    level,
                    seed,
                    network: network.clone(),
                }));
            }
        }
    }
    let (mps, jobs) = (number("--speed", 0.8), number("--jobs", 6.0) as usize);
    let records = or_exit(exam::exam(&tries, networks, mps, told(), jobs));
    let report = exam::report(&records);
    or_exit(std::fs::write(file, &report).map_err(|e| format!("{file}: {e}")));
    let summary = report.split("\"tries\"").next().unwrap_or_default();
    println!("{summary}");
}

/// The networks' folder: `--networks`, or `networks/` beside this program's source.
pub fn networks() -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("networks");
    arg("--networks").map_or(folder, PathBuf::from)
}

/// Does what the arguments ask for, if it needs no window: `false` if they ask for none of it.
pub fn run() -> bool {
    if let Some(file) = arg("--export") {
        let seeds = seeds(0..1000);
        assert!(
            seeds.end <= EXAM_SEEDS,
            "seeds from {EXAM_SEEDS} are for exams"
        );
        or_exit(std::fs::write(&file, export(seeds)).map_err(|e| format!("{file}: {e}")));
        return true;
    }
    if let Some(file) = arg("--picture") {
        let names = Course::named(arg("--arena").as_deref());
        let (seed, level) = (number("--course", 5.0) as u64, number("--level", 0.5));
        let arena = or_exit(Arena::new(&names, seed, level));
        or_exit(
            picture(&arena)
                .save(&file)
                .map_err(|e| format!("{file}: {e}")),
        );
        return true;
    }
    let folder = networks();
    if let Some(file) = arg("--replay") {
        let of = exam::Try {
            arena: arg("--arena").unwrap_or_else(|| "hurdles".into()),
            level: number("--level", 0.5),
            seed: seeds(EXAM_SEEDS..EXAM_SEEDS + 1).start,
            network: arg("--network").unwrap_or_else(|| "agility".into()),
        };
        let mps = number("--speed", 0.8);
        let record = or_exit(exam::replay(&of, &folder, mps, told(), Path::new(&file)));
        println!("{}", record.json());
        return true;
    }
    if let Some(out) = arg("--clip") {
        let of = exam::Try {
            arena: arg("--arena").unwrap_or_else(|| "hurdles".into()),
            level: number("--level", 0.5),
            seed: seeds(EXAM_SEEDS..EXAM_SEEDS + 1).start,
            network: arg("--network").unwrap_or_else(|| "agility".into()),
        };
        let views = arg("--view").unwrap_or_else(|| "side".into());
        let how = Clip {
            views: views.split(',').map(String::from).collect(),
            from_s: arg("--from").map(|_| number("--from", 0.0)),
            to_s: arg("--to").map(|_| number("--to", 0.0)),
            around: arg("--around"),
            frames: number("--frames", 12.0).max(1.0) as usize,
            film: std::env::args().any(|a| a == "--film"),
        };
        let mps = number("--speed", 0.8);
        let record = or_exit(clip(&of, &folder, mps, told(), Path::new(&out), &how));
        println!("{}", record.json());
        return true;
    }
    if let Some(file) = arg("--tiny") {
        let legged = or_exit(humanoid()).legged;
        let (inputs, outputs) = or_exit(exam::whole_size(&legged));
        let bytes = tiny_network(inputs, outputs, number("--scale", 0.0), 0);
        or_exit(std::fs::write(&file, bytes).map_err(|e| format!("{file}: {e}")));
        return true;
    }
    if let Some(file) = arg("--dump") {
        let of = exam::Try {
            arena: arg("--arena").unwrap_or_else(|| "warehouse".into()),
            level: number("--level", 0.5),
            seed: seeds(EXAM_SEEDS..EXAM_SEEDS + 1).start,
            network: arg("--network").unwrap_or_else(|| crate::WHOLE.into()),
        };
        let ticks = number("--ticks", 50.0) as usize;
        let dump = or_exit(exam::dump(&of, &folder, told(), ticks));
        or_exit(std::fs::write(&file, dump).map_err(|e| format!("{file}: {e}")));
        return true;
    }
    if let Some(file) = arg("--exam") {
        examine(&file, &folder);
        return true;
    }
    false
}
