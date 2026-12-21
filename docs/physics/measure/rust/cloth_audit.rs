// Copied to engine src/cloth/audit.rs (cloth clone b07937c) with `#[cfg(test)] mod audit;` in src/cloth/mod.rs.
// cargo test --release --lib cloth::audit -- --ignored --nocapture
//! Physics audit of the cloth: cantilever, hanging, drape. Run with --ignored --nocapture.

use bevy::math::{Mat3, Vec3};

use super::Fabric;
use super::colliders::{Collider, Form, Placed};
use super::pattern::Cut;
use super::solver::{ClothSim, Env};

const H: f32 = 1.0 / 960.0;

fn sheet(nx: u32, ny: u32, s: f32, fabric: &Fabric) -> (ClothSim, Vec<bevy::math::Vec2>) {
    let cut = Cut { spacing_m: s, cells: (nx, ny), panels: vec![(0, 0, nx, ny)], openings: vec![], layers: 1 };
    let p = cut.pattern(fabric);
    let start = p.flat.iter().map(|f| Vec3::new(f.x, f.y, 0.0)).collect();
    (ClothSim::new(&p, fabric.clone(), start, H), p.flat.clone())
}

fn collider(form: Form, friction: f32) -> Collider {
    Collider { geom: 0, body: 0, form, rbound: 1.0, friction, first: false, grips: false, fixed: true, may_sleep: true }
}

fn placed(i: usize, pos: Vec3) -> Placed {
    Placed { collider: i, pos, rot: Mat3::IDENTITY, velocity: Vec3::ZERO, spin: Vec3::ZERO, awake: false, moving: false }
}

fn run(sim: &mut ClothSim, colliders: &[Collider], placed: &[Placed], seconds: f32) {
    let env = Env { h: H, gravity: Vec3::new(0.0, 0.0, -9.81), wind: Vec3::ZERO, colliders, placed };
    for _ in 0..(seconds / H) as usize {
        sim.predict(&env);
        sim.solve(&env);
        sim.collide(&env);
        sim.finish(H);
    }
}

fn fabrics() -> [(Fabric, f32); 3] {
    // with the spacing of their garments
    [(Fabric::COTTON_JERSEY, 0.06), (Fabric::TERRY, 0.05), (Fabric::DENIM, 0.06)]
}

/// A strip clamped flat along its first two rows of points, sticking out `l` beyond them: angle of the chord from
/// the clamp's edge to the tip, below horizontal.
fn cantilever(fabric: &Fabric, s: f32, l: f32) -> f32 {
    let cells = (l / s).round() as u32 + 1;
    let wide = (0.03 / s).ceil().max(2.0) as u32;
    let (mut sim, flat) = sheet(wide, cells, s, fabric);
    let y0 = flat.iter().map(|f| f.y).fold(f32::INFINITY, f32::min);
    for (i, f) in flat.iter().enumerate() {
        if f.y < y0 + s * 1.5 {
            sim.w[i] = 0.0;
        }
    }
    run(&mut sim, &[], &[], 4.0);
    let edge = y0 + s;
    let tip: Vec<Vec3> = flat.iter().enumerate().filter(|(_, f)| f.y > y0 + cells as f32 * s - 1e-4).map(|(i, _)| sim.x[i]).collect();
    let tip = tip.iter().copied().sum::<Vec3>() / tip.len() as f32;
    (-tip.z).atan2(tip.y - edge).to_degrees()
}

#[test]
#[ignore]
fn audit_cantilever() {
    for (fabric, garment_s) in fabrics() {
        let c = (fabric.bending_n_m / (fabric.g_per_m2 / 1000.0 * 9.81)).cbrt();
        for &(s, l) in &[(0.005, 0.02), (0.005, 0.04), (0.005, 0.1), (0.01, 0.04), (0.01, 0.1), (garment_s, 2.0 * garment_s)] {
            println!("CANT {} c {:.4} spacing {s} overhang {l} angle {:.1}", fabric.name, c, cantilever(&fabric, s, l));
        }
    }
}

#[test]
#[ignore]
fn audit_hanging() {
    for (fabric, garment_s) in fabrics() {
        for s in [0.02, garment_s] {
            let n = (1.0 / s).round() as u32;
            let (mut sim, flat) = sheet((0.12 / s).round().max(2.0) as u32, n, s, &fabric);
            // hang it: rotate the flat sheet to vertical, top row pinned
            let ytop = flat.iter().map(|f| f.y).fold(f32::NEG_INFINITY, f32::max);
            for (i, f) in flat.iter().enumerate() {
                sim.x[i] = Vec3::new(f.x, 0.0, f.y - ytop);
                sim.p[i] = sim.x[i];
                if f.y > ytop - 1e-4 {
                    sim.w[i] = 0.0;
                }
            }
            run(&mut sim, &[], &[], 3.0);
            let low = flat.iter().enumerate().filter(|(_, f)| f.y < -ytop + 1e-4).map(|(i, _)| sim.x[i].z).sum::<f32>()
                / flat.iter().filter(|f| f.y < -ytop + 1e-4).count() as f32;
            let len = 2.0 * ytop;
            let expected = fabric.g_per_m2 / 1000.0 * 9.81 * len * len / (2.0 * fabric.stretch_n_per_m);
            println!("HANG {} spacing {s} length {len:.3} stretched {:.3} mm, expected {:.3} mm", fabric.name, (-low - len) * 1e3, expected * 1e3);
        }
    }
}

/// Shadow of the cloth on the floor, by 1 mm cells.
fn shadow_m2(sim: &ClothSim) -> f32 {
    let cell = 0.001;
    let n = 500;
    let mut hit = vec![false; n * n];
    for t in sim.triangles.iter() {
        let [a, b, c] = t.map(|i| sim.x[i as usize].truncate());
        let lo = a.min(b).min(c);
        let hi = a.max(b).max(c);
        let (i0, i1) = (((lo.x / cell) as i32 + n as i32 / 2).max(0), ((hi.x / cell) as i32 + n as i32 / 2 + 1).min(n as i32 - 1));
        let (j0, j1) = (((lo.y / cell) as i32 + n as i32 / 2).max(0), ((hi.y / cell) as i32 + n as i32 / 2 + 1).min(n as i32 - 1));
        for i in i0..=i1 {
            for j in j0..=j1 {
                let p = bevy::math::Vec2::new((i - n as i32 / 2) as f32 + 0.5, (j - n as i32 / 2) as f32 + 0.5) * cell;
                let d = |u: bevy::math::Vec2, v: bevy::math::Vec2| (v - u).perp_dot(p - u);
                let (d1, d2, d3) = (d(a, b), d(b, c), d(c, a));
                let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
                let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
                if !(neg && pos) {
                    hit[i as usize * n + j as usize] = true;
                }
            }
        }
    }
    hit.iter().filter(|&&h| h).count() as f32 * cell * cell
}

#[test]
#[ignore]
fn audit_drape() {
    // A 30 cm square on a disk of 18 cm (Cusick's 30 cm specimen and 18 cm disk), and a 36 cm one.
    for (fabric, garment_s) in fabrics() {
        for side in [0.30f32, 0.36] {
            for s in [0.01, 0.015, garment_s] {
                let n = (side / s).round() as u32;
                let (mut sim, _) = sheet(n, n, s, &fabric);
                let top = 0.3;
                for x in sim.x.iter_mut().chain(sim.p.iter_mut()) {
                    x.z = top + 0.01 + fabric.thickness_m / 2.0 + 0.001;
                }
                let colliders = [collider(Form::Cylinder { radius: 0.09, half: 0.01 }, 0.5), collider(Form::Plane, 0.5)];
                let placed = [placed(0, Vec3::new(0.0, 0.0, top)), placed(1, Vec3::ZERO)];
                run(&mut sim, &colliders, &placed, 4.0);
                let a = shadow_m2(&sim);
                let side_m = n as f32 * s;
                let disk = std::f32::consts::PI * 0.09 * 0.09;
                let full = side_m * side_m;
                // As if it were the circle of Cusick's test: scale by the share of a circle in a square.
                println!("DRAPE {} side {side_m:.3} spacing {s} shadow {a:.4} m2 DC(square) {:.3} lowest z {:.3}", fabric.name, (a - disk) / (full - disk), sim.x.iter().map(|x| x.z).fold(f32::INFINITY, f32::min));
            }
        }
    }
}

mod world {
    use bevy::prelude::*;

    use crate::catalog::MaterialSpec;
    use crate::cloth::{ClothShape, Garment, GarmentKind, Lay};
    use crate::scene::{BodyDef, BodyTree, GeomDef, JointDef, Pad, Shape, StaticGeom};
    use crate::sim::{Physics, headless_app};

    fn material(friction: f32) -> MaterialSpec {
        MaterialSpec { id: format!("friction {friction}"), density_kg_m3: 1000.0, friction, ..default() }
    }

    fn shape(app: &App, g: Entity) -> ClothShape {
        app.world().get::<ClothShape>(g).unwrap().clone()
    }

    fn run(app: &mut App, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            app.update();
        }
    }

    /// A towel laid flat across a 2 cm rail, at offsets to its grid: does it hang, or fall through?
    #[test]
    #[ignore]
    fn audit_rail() {
        for offset in [0.0f32, 0.0125, 0.025, 0.0375] {
            let mut app = headless_app(0);
            let rail = Vec3::new(0.0, 1.0, 0.0);
            app.world_mut().spawn((StaticGeom(GeomDef::new("floor", Shape::Box(Vec3::new(4.0, 0.1, 4.0)), 0.0, material(0.5))), Transform::from_xyz(0.0, -0.05, 0.0)));
            app.world_mut().spawn((StaticGeom(GeomDef::new("rail", Shape::Box(Vec3::new(0.02, 0.02, 0.8)), 0.0, material(0.4))), Transform::from_translation(rail)));
            let towel = app.world_mut().spawn((Garment::new(GarmentKind::HandTowel).laid(Lay::Flat), Transform::from_translation(rail + Vec3::new(offset, 0.03, 0.0)).with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)))).id();
            app.finish();
            app.cleanup();
            run(&mut app, 4.0);
            let s = shape(&app, towel);
            let (low, high) = s.bounds();
            println!("RAIL offset {offset} top {:.3} low {:.3} (rail top 1.01)", high.y, low.y);
        }
    }

    /// A towel on a slope as steep as `tan`, of a pad (its friction alone) or of plain stuff.
    fn slope_slide(tan: f32, friction: f32, pad: bool, stacked: bool) -> (f32, f32) {
        let mut app = headless_app(0);
        let tilt = Quat::from_rotation_z(tan.atan());
        let mut g = GeomDef::new("slope", Shape::Box(Vec3::new(1.5, 0.1, 1.5)), 0.0, material(friction));
        if pad {
            g.pad = Some(Pad { patch_radius_m: 0.005 });
        }
        app.world_mut().spawn((StaticGeom(g), Transform::from_rotation(tilt)));
        let up = tilt * Vec3::Y;
        let lay = |h: f32| Transform::from_translation(up * (0.05 + h)).with_rotation(tilt);
        let lower = app.world_mut().spawn((Garment::new(GarmentKind::DishTowel), lay(0.01))).id();
        let upper = stacked.then(|| {
            app.world_mut().spawn((Garment::new(GarmentKind::HandTowel), lay(0.03))).id()
        });
        app.finish();
        app.cleanup();
        app.update();
        // A breath of air keeps the cloth awake, so that it slides if it would.
        app.world_mut().resource_mut::<crate::weather::Weather>().wind_mps = Vec3::new(0.0, 0.0, 1e-4);
        let c0 = shape(&app, lower).center_of_mass();
        let u0 = upper.map(|u| shape(&app, u).center_of_mass());
        let down = tilt * Vec3::NEG_X;
        let mut trace = String::new();
        for k in 0..6 {
            run(&mut app, 0.5);
            let l = shape(&app, lower);
            let u = upper.map(|u| shape(&app, u));
            trace += &format!(" [{:.1}s {:.1}mm{} {}]", 0.5 * (k + 1) as f32, (l.center_of_mass() - c0).dot(down) * 1e3, if l.asleep { " zz" } else { "" },
                u.map_or(String::new(), |u| format!("up {:.1}mm{}", (u.center_of_mass() - u0.unwrap()).dot(down) * 1e3, if u.asleep { " zz" } else { "" })));
        }
        println!("TRACE tan {tan:.3} friction {friction} pad {pad} stacked {stacked}:{trace}");
        let c1 = shape(&app, lower).center_of_mass();
        let u1 = upper.map(|u| shape(&app, u).center_of_mass());
        let _ = (c0, u0);
        let along = |c: Vec3, h: f32| (c - lay(h).translation).dot(down);
        (along(c1, 0.01), u1.map_or(0.0, |u| along(u, 0.03)))
    }

    #[test]
    #[ignore]
    fn audit_friction() {
        for f in [0.4f32, 1.0] {
            let (moved, _) = slope_slide(0.0, f, false, false);
            println!("FLAT plain {f}: towel moved {:.1} mm", moved * 1e3);
            let (moved, _) = slope_slide(0.0, f, true, false);
            println!("FLAT pad {f}: towel moved {:.1} mm", moved * 1e3);
        }
        // A towel (fabric μ 0.6) on a pad of 0.5: the pad's friction alone, so it slides above 26.6°.
        for deg in [22.0f32, 25.0, 28.0, 31.0] {
            let (moved, _) = slope_slide(deg.to_radians().tan(), 0.5, true, false);
            println!("PAD 0.5 slope {deg} deg: towel moved {:.1} mm", moved * 1e3);
        }
        // On plain stuff of 0.3 the fabric's 0.6 counts: it slides above 31°.
        for deg in [28.0f32, 30.0, 33.0, 36.0] {
            let (moved, _) = slope_slide(deg.to_radians().tan(), 0.3, false, false);
            println!("PLAIN 0.3 slope {deg} deg: towel moved {:.1} mm", moved * 1e3);
        }
        // Terry (0.7) on a dish towel (0.6) on a high-friction board: cloth on cloth, the higher of the two?
        for deg in [28.0f32, 31.0, 34.0, 37.0] {
            let (lower, upper) = slope_slide(deg.to_radians().tan(), 1.2, false, true);
            println!("CLOTH slope {deg} deg: lower moved {:.1} mm, upper {:.1} mm", lower * 1e3, upper * 1e3);
        }
    }

    /// A plate on a vertical slide with a spring, as a scale; a towel dropped onto it from 10 cm. The
    /// plate's tree may sleep, as a basket's does.
    #[test]
    #[ignore]
    fn audit_scale() {
        let k = 2000.0;
        let mut app = headless_app(0);
        let mut frame = BodyDef::new("frame", JointDef::Fixed).at(Transform::from_xyz(0.0, 0.5, 0.0));
        let mut plate = BodyDef::new("plate", JointDef::Slide { axis: Vec3::Y, damping: 60.0, frictionloss: 0.0, spring_n_per_m: k, limits_m: None, start_m: 0.0 });
        plate.geoms.push(GeomDef::new("plate", Shape::Box(Vec3::new(0.8, 0.02, 0.8)), 1.0, material(0.5)));
        frame.children.push(plate);
        let tree = app.world_mut().spawn(BodyTree(frame)).id();
        let towel = app.world_mut().spawn((Garment::new(GarmentKind::DishTowel), Transform::from_xyz(0.0, 0.62, 0.0))).id();
        app.finish();
        app.cleanup();
        app.update();
        let mass: f32 = shape(&app, towel).mass_kg.iter().sum();
        // rest of the empty plate: run it without... take the reading before the towel lands
        let mut xs = Vec::new();
        for _ in 0..(6.0 * 60.0) as usize {
            app.update();
            let (x, _) = app.world().resource::<Physics>().slide(tree, "plate").unwrap();
            xs.push(x);
        }
        let x0 = -9.81 / k;
        let dt = 1.0 / 60.0;
        let impulse: f32 = xs.iter().map(|x| -(x - x0) * k * dt).sum();
        let t = xs.len() as f32 * dt;
        println!("SCALE towel {mass:.3} kg, weight {:.3} N; spring at the end {:.3} N; impulse over {t:.1} s {:.3} N·s, m·g·t after landing ~ {:.3}", mass * 9.81, -(xs[xs.len() - 1] - x0) * k, impulse, mass * 9.81 * (t - 0.14));
        for (i, x) in xs.iter().enumerate().step_by(30) {
            println!("SCALE t {:.2} force {:.3} N", i as f32 * dt, -(x - x0) * k);
        }
        println!("SCALE asleep {}", shape(&app, towel).asleep);
    }
}
