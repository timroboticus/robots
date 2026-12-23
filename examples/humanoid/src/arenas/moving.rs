//! Stations with things that move or with weather, for the exam and the show. The practice doesn't have them.

use bevy::prelude::*;
use engine::prelude::*;

use super::{Builder, LANE_M, Role};

fn material(id: &str, density_kg_m3: f32, friction: f32) -> MaterialSpec {
    MaterialSpec {
        id: id.into(),
        density_kg_m3,
        friction,
        source: "estimate".into(),
        ..default()
    }
}

/// A plank on a pivot, its near end down.
pub fn seesaw(b: &mut Builder) {
    let (lead, long, wide, thick) = (0.3, 2.4, 1.0, 0.04);
    let high = b.lerp(0.08, 0.20);
    // Its ends stay just above the floor.
    let most = 0.95 * ((high - thick / 2.0) / (long / 2.0)).asin();
    let middle = lead + long / 2.0;
    b.ground(middle - 0.03, 0.06, 0.0, wide, high - thick / 2.0 - 0.012)
        .color = Color::srgb(0.2, 0.2, 0.2);
    let joint = JointDef::Hinge {
        axis: Vec3::X,
        armature: 0.0,
        damping: 4.0,
        frictionloss: 0.5,
        limits_rad: Some((-most, most)),
        start_rad: most,
    };
    let mut body = BodyDef::new("seesaw", joint).at(Transform::from_xyz(0.0, high, -middle));
    let plank = Shape::Box(Vec3::new(wide, thick, long));
    let plank = GeomDef::solid("seesaw", plank, material("plywood", 600.0, 0.6));
    body.geoms.push(plank.colored(b.color));
    b.station.loose.push(body);
    b.station.length_m = long + 2.0 * lead;
}

/// Loose planks across two sleepers.
pub fn planks(b: &mut Builder) {
    const COUNT: usize = 8;
    let (lead, high, long, wide, thick) = (0.3, 0.04, 0.22, 1.4, 0.025);
    let (gap, skew) = (b.lerp(0.02, 0.14), b.lerp(0.0, 0.07));
    let whole = COUNT as f32 * (long + gap) + gap;
    for side in [-1.0, 1.0] {
        b.ground(lead, whole, side * 0.5, 0.08, high).color = Color::srgb(0.3, 0.25, 0.2);
    }
    for plank in 0..COUNT {
        let along = lead + gap + plank as f32 * (long + gap) + long / 2.0;
        let pose = Transform::from_xyz(0.0, high + thick / 2.0 + 0.002, -along)
            .with_rotation(Quat::from_rotation_y(skew * b.uniform(-1.0, 1.0)));
        let mut body = BodyDef::new(format!("plank{plank}"), JointDef::Free).at(pose);
        let shape = Shape::Box(Vec3::new(wide, thick, long));
        let geom = GeomDef::solid("plank", shape, material("pine", 500.0, 0.6));
        body.geoms.push(geom.colored(b.color));
        b.station.loose.push(body);
    }
    b.station.length_m = whole + 2.0 * lead;
}

/// Heavy bags that swing across the lane.
pub fn bags(b: &mut Builder) {
    // The posts stand clear of the widest swing.
    let (top, post, long) = (1.6, LANE_M / 2.0 + 0.35, 0.9);
    let (kg, swing) = (b.lerp(3.0, 9.0), b.lerp(0.5, 1.0));
    let mut along = 0.8;
    let mut side = b.side();
    for bag in 0..3 {
        if bag > 0 {
            along += b.uniform(1.2, 1.6);
        }
        b.obstacle(along - 0.03, 0.06, 0.0, 2.0 * post + 0.06, top, top + 0.06);
        for side in [-1.0, 1.0] {
            b.obstacle(along - 0.03, 0.06, side * post, 0.06, 0.0, top);
        }
        let joint = JointDef::Hinge {
            axis: Vec3::Z,
            armature: 0.0,
            damping: 0.0,
            frictionloss: 0.0,
            limits_rad: None,
            start_rad: side * swing * b.uniform(0.8, 1.0),
        };
        let pivot = Transform::from_xyz(0.0, top - 0.03, -along);
        let mut body = BodyDef::new(format!("bag{bag}"), joint).at(pivot);
        let leather = material("leather", 900.0, 0.6);
        let rope = Shape::Box(Vec3::new(0.02, long - 0.25, 0.02));
        let mut rope = GeomDef::new("rope", rope, 0.05, leather.clone()).at(Transform::from_xyz(
            0.0,
            -(long - 0.25) / 2.0,
            0.0,
        ));
        rope.collides = false;
        let shape = Shape::Cylinder {
            radius: 0.14,
            length: 0.5,
        };
        let sack = GeomDef::new("bag", shape, kg, leather)
            .at(Transform::from_xyz(0.0, -long, 0.0))
            .colored(b.color);
        body.geoms.extend([rope, sack]);
        b.station.loose.push(body);
        side = -side;
    }
    for block in &mut b.station.blocks {
        block.color = Color::srgb(0.25, 0.25, 0.3);
    }
    b.station.length_m = along + 0.8;
}

/// Thick mats that the feet sink into a little and catch on.
pub fn carpet(b: &mut Builder) {
    let high = b.lerp(0.008, 0.03);
    let mut along = 0.2;
    for _ in 0..3 {
        let (long, wide) = (b.uniform(0.6, 1.0), b.uniform(0.8, 1.4));
        let aside = b.uniform(-0.1, 0.1);
        let mat = b.ground(along, long, aside, wide, high);
        mat.friction = Some(1.3);
        mat.rolling_m = CARPET_ROLLING_M;
        along += long + b.uniform(0.2, 0.5);
    }
    b.station.length_m = along;
}

/// The whole floor is ice, with mats that grip here and there.
pub fn ice(b: &mut Builder) {
    b.station.weather = Some(Weather {
        floor_friction: Some(b.lerp(0.35, 0.08)),
        ..default()
    });
    let long = 5.0;
    b.ground(0.0, long, 0.0, LANE_M, 0.001).role = Role::Paint;
    for mat in 0..3 {
        let along = 0.5 + mat as f32 * 1.6 + b.uniform(0.0, 0.4);
        let aside = b.uniform(-0.3, 0.3);
        b.obstacle(along, b.lerp(0.9, 0.4), aside, 0.7, 0.0, 0.004);
        let mat = b.station.blocks.last_mut().expect("just added");
        (mat.color, mat.friction) = (Color::srgb(0.15, 0.15, 0.15), Some(1.0));
    }
    b.station.length_m = long;
}

/// Wind from the side, with gusts.
pub fn wind(b: &mut Builder) {
    let mps = b.side() * b.lerp(3.0, 14.0);
    b.station.weather = Some(Weather {
        wind_mps: Vec3::new(mps, 0.0, b.uniform(-0.3, 0.3) * mps),
        gusts: 0.3,
        ..default()
    });
    for line in 0..6 {
        b.line(0.04 + line as f32);
        // A flag beside the lane, which points where the wind goes.
        let (aside, along) = (-mps.signum() * (LANE_M / 2.0 + 0.2), 0.04 + line as f32);
        let pole = Transform::from_xyz(aside, 0.6, -along);
        b.block(pole, Vec3::new(0.02, 1.2, 0.02), Role::Paint).color = Color::srgb(0.3, 0.3, 0.3);
        let flag = Transform::from_xyz(aside + mps.signum() * 0.16, 1.1, -along);
        b.block(flag, Vec3::new(0.3, 0.18, 0.01), Role::Paint);
    }
    b.station.length_m = 5.08;
}

/// Dust in the air, which the depth camera gets echoes from, and on the floor.
pub fn dust(b: &mut Builder) {
    b.station.weather = Some(Weather {
        visibility_m: Some(b.lerp(25.0, 5.0)),
        floor_friction: Some(b.lerp(0.7, 0.45)),
        ..default()
    });
    // Only to see: sand that the wind left.
    for _ in 0..14 {
        let (along, aside) = (b.uniform(0.0, 4.4), b.uniform(-0.7, 0.4));
        let size = Vec3::new(b.uniform(0.2, 0.5), 0.002, b.uniform(0.2, 0.7));
        let pose = Transform::from_xyz(aside + size.x / 2.0, 0.001, -along - size.z / 2.0);
        let shade = b.uniform(0.8, 1.0);
        let color = b.color.to_srgba() * shade;
        b.block(pose, size, Role::Paint).color = color.with_alpha(1.0).into();
    }
    b.station.length_m = 5.08;
}
