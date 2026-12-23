//! The warehouse: a parcel on a low table to the left, mats and a pallet on the way, and a table to the right to
//! put it down on. `crate::carry` does the job; the stations only stand there.

use bevy::prelude::*;
use engine::prelude::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use super::{Builder, LANE_M, Load, Role};

/// From the middle of the lane to the edge of a table that faces it.
pub(super) const EDGE_M: f32 = 0.5;
const TABLE_M: Vec2 = Vec2::new(0.9, 0.4);
/// From that edge to the middle of the parcel, and of the place to put it down.
pub const IN_M: f32 = 0.06;

/// Where everything is in the frame of its station: x to the right, y up, z back.
#[derive(Clone, Debug)]
pub struct Layout {
    /// Half the size of the parcel: deep, up, and across the jaws.
    pub half: Vec3,
    pub kg: f32,
    /// The middle of the parcel as it stands on the first table.
    pub parcel: Vec3,
    /// Where its middle should be on the second table.
    pub place: Vec3,
    /// The tops of the two tables.
    pub tops: [f32; 2],
    /// Mats across the lane: where each begins, how long and how high.
    pub mats: Vec<[f32; 3]>,
    /// A pallet in the way: along, to the right, and its sizes.
    pub pallet: (Vec2, Vec3),
    pub length_m: f32,
    /// Where the middle of a parcel should be on the table of a `dropoff`, which stands alone.
    pub alone: Vec3,
}

impl Layout {
    /// The same for a seed and a level every time.
    pub fn new(seed: u64, level: f32) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x77617265);
        let mut uniform = |low: f32, high: f32| low + (high - low) * rng.random::<f32>();
        let lerp = |easy: f32, hard: f32| easy + (hard - easy) * level;
        // What the jaws carry at a walk and what stands when they let go: flatter ones slip out, taller ones tip.
        let half = Vec3::new(
            uniform(0.02, 0.03),
            uniform(0.037, 0.044),
            uniform(0.025, 0.03),
        );
        let tops = [uniform(0.3, 0.42), uniform(0.3, 0.42)];
        let aside = -(EDGE_M + IN_M);
        let parcel = Vec3::new(aside, tops[0] + half.y + 0.002, -(1.2 + uniform(-0.2, 0.2)));
        let mut along = 2.4;
        let mut mats = Vec::new();
        for _ in 0..2 {
            let long = uniform(0.4, 0.7);
            mats.push([along, long, lerp(0.006, 0.025)]);
            along += long + uniform(0.5, 0.8);
        }
        let side = if uniform(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
        let pallet = (
            Vec2::new(along + 0.3, side * lerp(0.55, 0.4)),
            Vec3::new(0.5, 0.14, 0.6),
        );
        along += 1.6;
        let place = Vec3::new(-aside, tops[1] + half.y, -(along + uniform(-0.2, 0.2)));
        let kg = uniform(0.1, 0.2);
        Self {
            half,
            kg,
            alone: Vec3::new(-aside, tops[1] + half.y, -(1.4 + uniform(-0.2, 0.2))),
            parcel,
            place,
            tops,
            mats,
            pallet,
            length_m: along + 1.4,
        }
    }
}

pub const PARCEL: &str = "parcel";
pub const WAREHOUSE: &str = "warehouse";
pub const PICKUP: &str = "pickup";
pub const DROPOFF: &str = "dropoff";

pub(super) fn cardboard(friction: f32) -> MaterialSpec {
    MaterialSpec {
        id: "cardboard".into(),
        density_kg_m3: 700.0,
        friction,
        source: "estimate".into(),
        ..default()
    }
}

/// A table that faces the lane with `at` on it, and a shelf of parcels behind it.
pub(super) fn table(b: &mut Builder, at: Vec3, top: f32) {
    let first = b.station.blocks.len();
    let steel = Color::srgb(0.35, 0.4, 0.5);
    let side = at.x.signum();
    let middle = side * (EDGE_M + TABLE_M.y / 2.0);
    let from = -at.z - TABLE_M.x / 2.0;
    b.obstacle(from, TABLE_M.x, middle, TABLE_M.y, 0.0, top);
    b.station.blocks.last_mut().expect("just added").color = steel;
    b.station.blocks[first].what = "table";
    let back = side * (EDGE_M + TABLE_M.y + 0.15);
    for high in [0.5, 0.95, 1.4] {
        b.obstacle(-at.z - 0.6, 1.2, back, 0.3, high - 0.03, high);
        b.station.blocks.last_mut().expect("just added").color = steel;
    }
    for end in [-0.6, 0.57] {
        b.obstacle(-at.z + end, 0.03, back, 0.3, 0.0, 1.4);
    }
    for (i, high) in [0.5, 0.95].into_iter().enumerate() {
        for k in 0..3 {
            let size = Vec3::new(0.2, b.uniform(0.12, 0.3), b.uniform(0.15, 0.3));
            let along = -at.z - 0.4 + 0.4 * k as f32 + b.uniform(-0.04, 0.04);
            let pose = Transform::from_xyz(back, high + size.y / 2.0, -along);
            let shade = 0.55 + 0.1 * ((i + k) % 3) as f32;
            b.block(pose, size, Role::Obstacle).color = Color::srgb(shade, shade * 0.8, 0.5);
        }
    }
    for block in &mut b.station.blocks[first + 1..] {
        block.what = "shelf";
    }
}

/// The mark where to put it down.
pub(super) fn mark(b: &mut Builder, place: Vec3, top: f32) {
    let mark = Transform::from_translation(place.with_y(top + 0.001));
    let size = Vec3::new(0.1, 0.002, 0.1);
    b.block(mark, size, Role::Paint).color = Color::srgb(0.95, 0.8, 0.1);
    b.station.mark = Some(place.with_y(top));
}

fn parcel(b: &mut Builder, layout: &Layout) {
    let load = Load {
        name: PARCEL,
        at: layout.parcel,
        half: layout.half,
        kg: layout.kg,
        friction: 0.6,
        both_hands: false,
        within_m: 0.05,
    };
    carton(b, load, Color::srgb(0.85, 0.3, 0.2));
}

/// A box of cardboard to carry.
pub(super) fn carton(b: &mut Builder, load: Load, color: Color) {
    let mut body = BodyDef::new(load.name, JointDef::Free).at(Transform::from_translation(load.at));
    let shape = Shape::Box(2.0 * load.half);
    let geom = GeomDef::new(load.name, shape, load.kg, cardboard(load.friction));
    body.geoms.push(geom.colored(color));
    b.station.loose.push(body);
    b.station.load = Some(load);
}

/// Only the table with the parcel: it is carried through what comes before the next `dropoff`.
pub(crate) fn pickup(b: &mut Builder) {
    let layout = Layout::new(b.seed, b.level);
    table(b, layout.parcel, layout.tops[0]);
    parcel(b, &layout);
    b.station.length_m = 2.4;
    b.path(0.0, 0.0);
    b.path(2.4, 0.0);
}

/// Only the table to put down on.
pub(crate) fn dropoff(b: &mut Builder) {
    let layout = Layout::new(b.seed, b.level);
    table(b, layout.alone, layout.tops[1]);
    mark(b, layout.alone, layout.tops[1]);
    b.station.length_m = 2.8;
    b.path(0.0, 0.0);
    b.path(2.8, 0.0);
}

pub(crate) fn warehouse(b: &mut Builder) {
    let layout = Layout::new(b.seed, b.level);
    table(b, layout.parcel, layout.tops[0]);
    table(b, layout.place, layout.tops[1]);
    mark(b, layout.place, layout.tops[1]);

    for [along, long, high] in &layout.mats {
        let mat = b.ground(*along, *long, 0.0, LANE_M, *high);
        mat.color = Color::srgb(0.15, 0.15, 0.15);
        mat.friction = Some(1.0);
        mat.what = "mat";
    }
    let (at, size) = layout.pallet;
    b.obstacle(at.x - size.z / 2.0, size.z, at.y, size.x, 0.0, size.y);
    let pallet = b.station.blocks.last_mut().expect("just added");
    (pallet.color, pallet.what) = (Color::srgb(0.7, 0.55, 0.35), "pallet");
    // Past the first table in the middle of the lane, around the pallet, and back to the middle.
    let clear = -at.y.signum() * (size.x / 2.0 + 0.45 - at.y.abs()).max(0.0);
    b.path(0.0, 0.0);
    b.path(at.x - size.z / 2.0 - 0.7, 0.0);
    b.path(at.x - size.z / 2.0 - 0.1, clear);
    b.path(at.x + size.z / 2.0 + 0.1, clear);
    b.path(at.x + size.z / 2.0 + 0.7, 0.0);
    b.path(layout.length_m, 0.0);

    parcel(b, &layout);
    b.station.length_m = layout.length_m;
}
