// An example in objects (rooms clone 09c51b8): cargo run --release --example tip, with the engine patched to the rooms clone.
//! A drawer that is shut hard: does what lies in it slide, as on a real one?

use bevy::prelude::*;
use engine::prelude::*;
use objects::{Cabinet, Fittings, Row};

fn main() {
    let cab = Cabinet {
        size: Vec3::new(0.8, 0.78, 0.48),
        plinth_m: 0.05,
        legs: false,
        rows: (0..4).map(|_| (Row::Drawers(1), 1.0)).collect(),
        color: Color::WHITE,
        front_color: Color::WHITE,
        fittings: Fittings { travel_m: 0.33, runner_mu: 0.2, ..default() },
        fixed_fronts: false,
        top_surface: true,
        back: true,
    };
    let built = cab.build();
    let k = built.moving.len() - 1;
    let part = &built.moving[k];
    let travel = part.limits.1;
    let m = part.mass_kg();
    let bottom = part
        .panels
        .iter()
        .filter(|p| p.size.y < p.size.x && p.size.y < p.size.z)
        .min_by(|a, b| a.center.y.total_cmp(&b.center.y))
        .unwrap();
    println!("drawer {} {m:.2} kg, friction {:.2} N, bottom {} at {:?}", part.name, part.friction, bottom.name, bottom.center);
    for v in [0.3f32, 0.6, 1.0, 1.5] {
        let spring = (m * v * v + 2.0 * part.friction * travel) / (travel * travel);
        let mut app = headless_app(0);
        let mut body = built.body("chest", Transform::IDENTITY, false, &[(k, travel)]);
        let child = body.children.iter_mut().find(|c| c.name == part.name).unwrap();
        if let JointDef::Slide { spring_n_per_m, .. } = &mut child.joint {
            *spring_n_per_m = spring;
        }
        let tree = app.world_mut().spawn(BodyTree(body)).id();
        let at = part.pose(travel).transform_point(bottom.center) + Vec3::Y * (bottom.size.y / 2.0 + 0.025 + 0.0005);
        let mut item = BodyDef::new("item", JointDef::Free).at(Transform::from_translation(at));
        item.geoms.push(GeomDef::new("item", Shape::Box(Vec3::new(0.1, 0.05, 0.1)), 0.3, objects::Stuff::Plastic.spec()));
        let item = app.world_mut().spawn(BodyTree(item)).id();
        app.finish();
        app.cleanup();
        let mut fastest = 0.0f32;
        let mut rel0 = None;
        for _ in 0..180 {
            app.update();
            let (x, vel) = app.world().resource::<Physics>().slide(tree, &part.name).unwrap();
            fastest = fastest.max(vel.abs());
            let z = app.world().get::<Transform>(item).unwrap().translation.z;
            let rel = z - (x - travel);
            rel0.get_or_insert(rel);
        }
        let (x, _) = app.world().resource::<Physics>().slide(tree, &part.name).unwrap();
        let p = app.world().get::<Transform>(item).unwrap().translation;
        let slid = p.z - at.z - (x - travel);
        println!("shut at {fastest:.2} m/s (aimed {v}): drawer at {:.3} m, item slid {:.1} mm in it; expected v²/(2 μ g) = {:.1} mm", x, slid * 1e3, -v * v / (2.0 * 0.4 * 9.81) * 1e3);
    }
}
