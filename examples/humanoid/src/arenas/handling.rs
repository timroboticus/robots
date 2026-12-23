//! Things that only a network for the whole body carries: a box for two hands, and a thing that stands on the
//! floor. The stations only stand there.

use bevy::prelude::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use super::warehouse::{EDGE_M, IN_M, carton, mark, table};
use super::{Builder, Load, Role};

pub const BOX: &str = "box";
pub const FLOOR: &str = "floor";

/// Where everything is in the frame of its station: x to the right, y up, z back.
#[derive(Clone, Debug)]
pub struct Layout {
    pub load: Load,
    /// The top of the table that the thing stands on, if it stands on one.
    pub from_top: Option<f32>,
    /// Where the middle of its bottom should end, and the top of the table there, if that is on one.
    pub mark: Vec3,
    pub to_top: Option<f32>,
    pub length_m: f32,
}

impl Layout {
    /// A box of 0.3 kg (level 0) to 1 kg, 20 to 30 cm wide and 15 to 20 cm deep and high, on a table of 0.35 to
    /// 0.6 m to the left. It goes 2 to 4 m along the lane: onto a table to the right, or onto the floor.
    pub fn of_box(seed: u64, level: f32) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x626f78);
        let mut uniform = |low: f32, high: f32| low + (high - low) * rng.random::<f32>();
        let half = Vec3::new(uniform(0.075, 0.1), uniform(0.075, 0.1), uniform(0.1, 0.15));
        let tops = [uniform(0.35, 0.6), uniform(0.35, 0.6)];
        let aside = EDGE_M + half.x + 0.03;
        let along = 1.2 + uniform(-0.2, 0.2);
        let to = along + uniform(2.0, 4.0);
        let to_floor = uniform(0.0, 1.0) < 0.5;
        let on_floor = Vec3::new(uniform(-0.2, 0.2), 0.0, -to);
        Self {
            load: Load {
                name: BOX,
                at: Vec3::new(-aside, tops[0] + half.y + 0.002, -along),
                half,
                kg: 0.3 + 0.7 * level,
                friction: 0.6,
                both_hands: true,
                within_m: 0.08,
            },
            from_top: Some(tops[0]),
            mark: if to_floor {
                on_floor
            } else {
                Vec3::new(aside, tops[1], -to)
            },
            to_top: (!to_floor).then_some(tops[1]),
            length_m: to + 1.4,
        }
    }

    /// A thing like the warehouse's parcel that stands on the floor, left of the middle of the lane. It goes onto
    /// a table to the right, 2 to 3 m along the lane.
    pub fn of_floor(seed: u64, _level: f32) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x666c6f6f72);
        let mut uniform = |low: f32, high: f32| low + (high - low) * rng.random::<f32>();
        let half = Vec3::new(
            uniform(0.02, 0.03),
            uniform(0.037, 0.044),
            uniform(0.025, 0.03),
        );
        let top = uniform(0.3, 0.42);
        let along = 1.2 + uniform(-0.2, 0.2);
        let to = along + uniform(2.0, 3.0);
        Self {
            load: Load {
                name: FLOOR,
                at: Vec3::new(-uniform(0.25, 0.45), half.y + 0.002, -along),
                half,
                kg: uniform(0.1, 0.2),
                friction: 0.6,
                both_hands: false,
                within_m: 0.05,
            },
            from_top: None,
            mark: Vec3::new(EDGE_M + IN_M, top, -to),
            to_top: Some(top),
            length_m: to + 1.4,
        }
    }
}

fn build(b: &mut Builder, layout: Layout, color: Color) {
    if let Some(top) = layout.from_top {
        table(b, layout.load.at, top);
    }
    match layout.to_top {
        Some(top) => {
            table(b, layout.mark, top);
            mark(b, layout.mark, top);
        }
        None => {
            let size = 2.0 * layout.load.half.with_y(0.001);
            let pose = Transform::from_translation(layout.mark.with_y(0.001));
            b.block(pose, size, Role::Paint).color = Color::srgb(0.95, 0.8, 0.1);
            b.station.mark = Some(layout.mark);
        }
    }
    b.station.length_m = layout.length_m;
    b.path(0.0, 0.0);
    b.path(layout.length_m, 0.0);
    carton(b, layout.load, color);
}

pub(crate) fn box_(b: &mut Builder) {
    build(
        b,
        Layout::of_box(b.seed, b.level),
        Color::srgb(0.75, 0.55, 0.3),
    );
}

pub(crate) fn floor(b: &mut Builder) {
    build(
        b,
        Layout::of_floor(b.seed, b.level),
        Color::srgb(0.85, 0.3, 0.2),
    );
}
