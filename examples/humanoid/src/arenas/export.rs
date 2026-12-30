//! Layouts of the fixed stations as JSON, for the practice on the graphics card. training's `practice.layouts` reads it
//! and has the format.

use std::fmt::Write;

use bevy::prelude::*;

use super::{BETWEEN_M, Gait, KINDS, LEAD_M, Role, Station};

/// Friction of a box that names none, and of the floor: the plywood and the concrete of `crate::begin`.
const PLYWOOD: &str = "plywood";
const CONCRETE: &str = "concrete";

/// A box in the practice's frame, x to the right, y ahead and z up: middle, half sizes, turn (w, x, y, z).
pub fn practice_box(pose: &Transform, size: Vec3) -> [f32; 10] {
    let (at, turn) = (pose.translation, pose.rotation);
    [
        at.x,
        -at.z,
        at.y,
        size.x / 2.0,
        size.z / 2.0,
        size.y / 2.0,
        turn.w,
        turn.x,
        -turn.z,
        turn.y,
    ]
}

fn list(numbers: impl IntoIterator<Item = f32>) -> String {
    // Without the sign of a zero.
    let numbers = numbers
        .into_iter()
        .map(|n| format!("{:.5}", (n * 1e5).round() / 1e5 + 0.0));
    let numbers: Vec<String> = numbers.collect();
    format!("[{}]", numbers.join(","))
}

fn lists(rows: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", rows.into_iter().collect::<Vec<_>>().join(","))
}

fn layout(station: &Station, seed: u64, level: f32) -> String {
    let boxes = station
        .solids()
        .map(|b| list(practice_box(&b.pose, b.size)));
    let obstacle = station.solids().map(|b| u8::from(b.role == Role::Obstacle));
    let obstacle: Vec<String> = obstacle.map(|o| o.to_string()).collect();
    format!(
        r#"{{"level":{level:.5},"seed":{seed},"length":{:.5},"boxes":{},"obstacle":[{}],"void":{},"path":{}}}"#,
        station.length_m,
        lists(boxes),
        obstacle.join(","),
        lists(station.voids.iter().map(|v| list([v.0, v.1]))),
        lists(station.path.iter().map(|p| list([p.x, p.y]))),
    )
}

/// A point in the practice's frame.
fn point(at: Vec3) -> String {
    list([at.x, -at.z, at.y])
}

/// A station with something to carry: its boxes as in [`layout`], with what each is and its friction, the thing
/// and the mark.
fn carrying(station: &Station, seed: u64, level: f32, plywood: f32) -> String {
    let what: Vec<String> = station
        .solids()
        .map(|b| format!("\"{}\"", b.what))
        .collect();
    let friction = station.solids().map(|b| b.friction.unwrap_or(plywood));
    let thing = station.load.as_ref().map_or("null".into(), |load| {
        format!(
            r#"{{"name":"{}","at":{},"half":{},"kg":{:.5},"friction":{:.5},"both_hands":{},"within":{:.5}}}"#,
            load.name,
            point(load.at),
            list([load.half.x, load.half.z, load.half.y]),
            load.kg,
            load.friction,
            load.both_hands,
            load.within_m,
        )
    });
    let mark = station.mark.map_or("null".into(), point);
    let all = layout(station, seed, level);
    format!(
        r#"{},"what":[{}],"friction":{},"thing":{thing},"mark":{mark}}}"#,
        all.trim_end_matches('}'),
        what.join(","),
        list(friction),
    )
}

/// Every fixed station for each of `seeds`, the levels spread evenly from 0 to 1 over them, and as many layouts
/// of every station with something to carry.
pub fn export(seeds: std::ops::Range<u64>) -> String {
    let count = (seeds.end - seeds.start).max(2) as f32;
    let materials = parts::catalog().materials;
    let friction = |id: &str| materials.get(id).map_or(0.5, |m| m.friction);
    let mut json = format!(
        "{{\"lane_m\":1.6,\"lead_m\":{},\"between_m\":{BETWEEN_M:.1},\"seed_step\":7919,\"floor_friction\":{:.5},\"carrying\":{{",
        list([LEAD_M.start, LEAD_M.end]),
        friction(CONCRETE),
    );
    let loaded = |kind: &usize| {
        let station = Station::new(*kind, 0, 0.0);
        station.load.is_some() || station.mark.is_some()
    };
    for (i, kind) in (0..KINDS.len()).filter(loaded).enumerate() {
        let comma = if i > 0 { "," } else { "" };
        let layouts = seeds.clone().map(|seed| {
            let level = (seed - seeds.start) as f32 / (count - 1.0);
            carrying(
                &Station::new(kind, seed, level),
                seed,
                level,
                friction(PLYWOOD),
            )
        });
        let layouts = layouts.collect::<Vec<_>>().join(",\n");
        write!(
            json,
            "{comma}\n\"{}\":{{\"layouts\":[\n{layouts}]}}",
            KINDS[kind].name
        )
        .expect("to a string");
    }
    json += "},\"stations\":{";
    let fixed = KINDS.iter().enumerate().filter(|(_, k)| k.fixed);
    for (i, (kind, about)) in fixed.enumerate() {
        let gait = match about.gait {
            Gait::Walk => "walk",
            Gait::Crouch => "crouch",
            Gait::Leap => "leap",
            Gait::Balance => "balance",
        };
        let comma = if i > 0 { "," } else { "" };
        let layouts = seeds.clone().map(|seed| {
            let level = (seed - seeds.start) as f32 / (count - 1.0);
            layout(&Station::new(kind, seed, level), seed, level)
        });
        let layouts = layouts.collect::<Vec<_>>().join(",\n");
        write!(
            json,
            "{comma}\n\"{}\":{{\"gait\":\"{gait}\",\"layouts\":[\n{layouts}]}}",
            about.name
        )
        .expect("to a string");
    }
    json + "}}\n"
}
