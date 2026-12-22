//! `cargo run --release --example check -- [ROBOT.ron] [--json]`: checks a robot of `robots/` with framework's
//! `check`: errors and warnings, mass and power budgets, overlapping parts, what holds each joint, roles. Exits
//! with 1 if it fails.

use framework::check::{RobotFile, check};
use starter::catalog;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let json = args.iter().any(|a| a == "--json");
    let file = args.iter().find(|a| !a.starts_with("--"));
    let file = file.map_or("my_robot.ron", String::as_str);
    let ours = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("robots")
        .join(file);
    let path = if ours.exists() { ours } else { file.into() };
    let robot = RobotFile::read(&path, None, &[]).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2);
    });
    let report = check(&robot, &catalog());
    if json {
        println!("{}", serde_json::to_string_pretty(&report).unwrap());
    } else {
        print!("{report}");
    }
    if !report.passed() {
        std::process::exit(1);
    }
}
