// An example in objects (rooms clone 09c51b8): cargo run --release --example tip, with the engine patched to the rooms clone.
//! Stability of the built cabinets: what pull at a handle, or load on an open drawer, tips them over
//! their front edge if they stood free.

use bevy::prelude::*;
use objects::{Built, Cabinet, Fittings, Motion, Row};

fn mass_center(built: &Built, open: &[f32]) -> (f32, Vec3) {
    let mut m = 0.0;
    let mut c = Vec3::ZERO;
    for p in &built.panels {
        m += p.mass_kg();
        c += p.center * p.mass_kg();
    }
    for (k, part) in built.moving.iter().enumerate() {
        let pose = part.pose(open[k]);
        for p in &part.panels {
            m += p.mass_kg();
            c += pose.transform_point(p.center) * p.mass_kg();
        }
    }
    (m, c / m)
}

fn front_edge(built: &Built) -> f32 {
    built
        .panels
        .iter()
        .filter(|p| p.center.y - p.size.y / 2.0 < 1e-3)
        .map(|p| p.center.z + p.size.z / 2.0)
        .fold(f32::NEG_INFINITY, f32::max)
}

fn report(name: &str, cab: Cabinet) {
    let built = cab.build();
    let n = built.moving.len();
    let closed = vec![0.0; n];
    let (m, c) = mass_center(&built, &closed);
    let edge = front_edge(&built);
    let w = m * 9.81;
    let full: Vec<f32> = built.moving.iter().map(|p| p.limits.1).collect();
    let (_, call) = mass_center(&built, &full);
    println!(
        "{name}: {:.2} x {:.2} x {:.2} m, {m:.1} kg, centre {:.0} mm behind the front edge, {:.0} mm up; all open: {:.0} mm behind{}",
        cab.size.x, cab.size.y, cab.size.z, (edge - c.z) * 1e3, c.y * 1e3, (edge - call.z) * 1e3,
        if call.z > edge { " -> TIPS BY ITSELF" } else { "" }
    );
    let mut worst_pull = f32::INFINITY;
    let mut worst_load = f32::INFINITY;
    for (k, part) in built.moving.iter().enumerate() {
        let mut open = closed.clone();
        open[k] = part.limits.1;
        let (_, co) = mass_center(&built, &open);
        let handle = part.handle_at(part.limits.1);
        let pull = w * (edge - co.z) / handle.y.max(0.01);
        let kind = match part.motion {
            Motion::Slide { .. } => "drawer",
            Motion::Hinge { .. } => "door/flap",
        };
        let load = if matches!(part.motion, Motion::Slide { .. }) {
            // on the front of the open drawer (ASTM F2057: 50 lb on each open drawer in turn)
            w * (edge - co.z) / (handle.z - edge).max(0.001)
        } else {
            f32::INFINITY
        };
        worst_pull = worst_pull.min(pull);
        worst_load = worst_load.min(load);
        println!(
            "   {kind} {k}: handle {:.2} m up; open, pulling {:.0} N tips it; {} kg on its front tips it; to open {:.1} N",
            handle.y, pull,
            if load.is_finite() { format!("{:.1}", load / 9.81) } else { "-".into() }, part.force_n
        );
    }
    println!("   worst: pull {worst_pull:.0} N, load {:.1} kg (F2057 asks 22.7 kg)", worst_load / 9.81);
}

fn main() {
    let cab = |w: f32, h: f32, d: f32, plinth: f32, legs: bool, rows: Vec<(Row, f32)>, fit: Fittings, top: bool| Cabinet {
        size: Vec3::new(w, h, d),
        plinth_m: plinth,
        legs,
        rows,
        color: Color::WHITE,
        front_color: Color::WHITE,
        fittings: fit,
        fixed_fronts: false,
        top_surface: top,
        back: true,
    };
    let chest = |h: f32, n: usize| {
        let fit = Fittings { travel_m: 0.33, runner_mu: 0.2, ..default() };
        cab(0.8, h, 0.48, 0.05, false, (0..n).map(|_| (Row::Drawers(1), 1.0)).collect(), fit, true)
    };
    report("bedroom chest of drawers, low", chest(0.78, 4));
    report("bedroom chest of drawers, high", chest(1.0, 4));
    report("child chest of drawers", chest(0.78, 3));
    let wardrobe = |w: f32, h: f32, d: f32| {
        let fit = Fittings { handle_height_m: Some(0.85), catch_n: 4.0, ..default() };
        cab(w, h, d, 0.08, false, vec![(Row::Doors(2), 1.0), (Row::Doors(2), 1.0), (Row::Doors(2), 2.2)], fit, false)
    };
    report("wardrobe, narrow", wardrobe(1.0, 2.36, 0.58));
    report("wardrobe, wide", wardrobe(1.2, 2.0, 0.6));
    let hall = |w: f32, h: f32, d: f32| {
        let fit = Fittings { handle_height_m: Some(0.85), catch_n: 4.0, ..default() };
        cab(w, h, d, 0.08, false, vec![(Row::Doors(2), 1.0), (Row::Doors(2), 2.0)], fit, false)
    };
    report("hall wardrobe, shallow", hall(0.6, 2.36, 0.4));
    let open_shelf = |w: f32, h: f32, d: f32| cab(w, h, d, 0.06, false, vec![(Row::Open, 1.0); 4], Fittings::default(), false);
    report("bookcase, tall narrow", open_shelf(0.4, 2.02, 0.28));
    report("bookcase, tall", open_shelf(0.8, 2.02, 0.28));
    let night = cab(0.4, 0.45, 0.35, 0.1, true, vec![(Row::Drawers(1), 0.4), (Row::Open, 0.6)], Fittings { travel_m: 0.28, ..default() }, true);
    report("bedside table", night);
    let pedestal = cab(0.42, 0.6, 0.55, 0.1, true, vec![(Row::Drawers(1), 1.0), (Row::Drawers(1), 1.0), (Row::Drawers(1), 1.5)], Fittings { travel_m: 0.42, ..default() }, true);
    report("office pedestal", pedestal);
    let tv = cab(1.2, 0.4, 0.4, 0.05, false, vec![(Row::Drawers(2), 1.0)], Fittings { travel_m: 0.32, handle_height_m: Some(0.35), ..default() }, true);
    report("TV bench with drawers", tv);
    let side = cab(1.2, 0.7, 0.4, 0.1, true, vec![(Row::Doors(2), 0.75), (Row::Drawers(2), 0.25)], Fittings::default(), true);
    report("sideboard", side);
}
