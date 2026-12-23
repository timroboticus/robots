//! Stations of boxes that don't move. The first seven are `robots_gym::Ninja`'s, taken from it.

use bevy::prelude::*;
use robots_gym::Ninja;

use super::{Builder, LANE_M, Role};

/// Clear height under a bar or a roof, easy and hard. With straight legs the robot is 1.00 m to the top of its
/// head guard, and with its top at 0.93 m one leg alone already takes 91 % of the knee's peak torque.
pub const CLEAR_M: (f32, f32) = (1.05, 0.94);

/// The station as `Ninja` builds it alone, moved to our frame.
fn ninja(b: &mut Builder, name: &str) {
    let (lane, _) = Ninja::course(b.seed, b.level, Some(&[name.to_string()])).expect("its name");
    let (_, from, to) = lane.stations[0];
    let back = lane.start_pose().compute_affine().inverse();
    for piece in &lane.pieces {
        let pose = Transform::from_matrix(Mat4::from(back * piece.pose.compute_affine()));
        let pose = Transform::from_xyz(0.0, 0.0, from) * pose;
        b.block(pose, piece.size, Role::Ground).role = if piece.paint {
            Role::Paint
        } else {
            Role::Ground
        };
    }
    b.station.length_m = to - from;
}

pub fn sprint(b: &mut Builder) {
    ninja(b, "sprint");
}

pub fn hurdles(b: &mut Builder) {
    ninja(b, "hurdles");
}

pub fn slabs(b: &mut Builder) {
    ninja(b, "slabs");
}

pub fn boxes(b: &mut Builder) {
    ninja(b, "boxes");
}

pub fn gaps(b: &mut Builder) {
    ninja(b, "gaps");
    b.station.voids.push((0.4, b.station.length_m - 0.35));
}

pub fn ramps(b: &mut Builder) {
    ninja(b, "ramps");
}

pub fn beam(b: &mut Builder) {
    ninja(b, "beam");
    b.station.voids.push((0.55, 2.45));
}

/// Stepping stones, left and right in turn.
pub fn stones(b: &mut Builder) {
    const HIGH: f32 = 0.12;
    let (long, wide) = (b.lerp(0.45, 0.30), b.lerp(0.6, 0.32));
    let (gap, sway) = (b.lerp(0.03, 0.15), b.lerp(0.0, 0.12));
    b.ground(0.0, 0.4, 0.0, LANE_M, HIGH);
    b.path(0.0, 0.0);
    let mut along = 0.4;
    let mut side = b.side();
    for _ in 0..8 {
        along += gap * b.uniform(0.7, 1.0);
        let aside = side * sway * b.uniform(0.5, 1.0);
        b.ground(along, long, aside, wide, HIGH);
        b.path(along + long / 2.0, aside);
        along += long;
        side = -side;
    }
    along += gap;
    b.ground(along, 0.4, 0.0, LANE_M, HIGH);
    b.station.voids.push((0.4, along));
    b.station.length_m = along + 0.4;
    b.path(along + 0.4, 0.0);
}

/// Up, a landing, and down again.
pub fn stairs(b: &mut Builder) {
    const STEPS: usize = 3;
    let (rise, tread) = (b.lerp(0.04, 0.15), b.lerp(0.34, 0.26));
    let landing = b.uniform(0.6, 1.0);
    for step in 0..STEPS {
        let high = (step + 1) as f32 * rise;
        b.ground(step as f32 * tread, tread, 0.0, LANE_M, high);
        let down = (2 * STEPS - 1 - step) as f32 * tread + landing;
        b.ground(down, tread, 0.0, LANE_M, high);
    }
    let up = STEPS as f32 * tread;
    b.ground(up, landing, 0.0, LANE_M, (STEPS + 1) as f32 * rise);
    b.station.length_m = 2.0 * up + landing;
}

/// Long steps up and down, then one alone.
pub fn kerbs(b: &mut Builder) {
    let step = b.lerp(0.03, 0.14);
    let first = step * b.uniform(0.6, 1.0);
    let second = first + step * b.uniform(0.6, 1.0);
    let third = (step * b.uniform(0.6, 1.0)).max(second - step);
    let mut along = 0.0;
    for high in [first, second, third] {
        let long = b.uniform(0.5, 0.9);
        b.ground(along, long, 0.0, LANE_M, high);
        along += long;
    }
    along += b.uniform(0.6, 0.9);
    b.ground(along, 0.2, 0.0, LANE_M, step);
    b.station.length_m = along + 0.2;
}

/// Low blocks, each at its own height.
pub fn rubble(b: &mut Builder) {
    let (wide, long, rise) = (LANE_M / 4.0, 0.3, b.lerp(0.01, 0.08));
    for row in 0..6 {
        for column in 0..4 {
            let share = b.uniform(0.0, 1.0);
            let aside = (column as f32 - 1.5) * wide;
            let shade = 0.75 + 0.25 * share;
            let color = b.color.to_srgba() * shade;
            b.ground(row as f32 * long, long, aside, wide, 0.01 + share * rise)
                .color = color.with_alpha(1.0).into();
        }
    }
    b.station.length_m = 6.0 * long;
}

/// A bank beside the middle of the lane. The path goes onto it over its low edge, along it, and off again.
pub fn sideslope(b: &mut Builder) {
    let (lead, long, wide) = (0.6, 2.8, 0.9);
    let (side, bank) = (b.side(), b.lerp(3.0f32.to_radians(), 14.0f32.to_radians()));
    // Its low edge is 5 cm on the other side of the middle, at the floor.
    let middle = side * (wide / 2.0 * bank.cos() - 0.05);
    let top = 0.002 + wide / 2.0 * bank.sin();
    let turn = Quat::from_rotation_z(side * bank);
    let size = Vec3::new(wide, 0.1, long);
    b.tilted(lead + long / 2.0, middle, top, size, turn);
    let (on, off) = (side * 0.25, -side * 0.3);
    let length = long + 2.0 * lead;
    for (along, aside) in [
        (0.0, 0.0),
        (lead - 0.1, off),
        (lead + 0.6, on),
        (length - lead - 0.6, on),
        (length - lead + 0.1, off),
        (length, 0.0),
    ] {
        b.path(along, aside);
    }
    b.station.length_m = length;
}

/// A beam that turns.
pub fn zigzag(b: &mut Builder) {
    const HIGH: f32 = 0.1;
    let (wide, sway) = (b.lerp(0.50, 0.24), b.side() * b.lerp(0.10, 0.40));
    let points = [
        Vec2::new(0.5, 0.0),
        Vec2::new(1.5, sway),
        Vec2::new(2.5, -sway),
        Vec2::new(3.5, 0.0),
    ];
    b.ground(0.0, 0.5, 0.0, LANE_M, HIGH);
    b.ground(3.5, 0.5, 0.0, LANE_M, HIGH);
    b.path(0.0, 0.0);
    for (from, to) in points.iter().zip(&points[1..]) {
        let (middle, way) = ((from + to) / 2.0, to - from);
        // Longer by its width, so that two meet without a notch.
        let size = Vec3::new(wide, HIGH, way.length() + wide);
        let turn = Quat::from_rotation_y(f32::atan2(-way.y, way.x));
        b.tilted(middle.x, middle.y, HIGH, size, turn);
        b.path(from.x, from.y);
    }
    b.path(3.5, 0.0);
    b.path(4.0, 0.0);
    b.station.voids.push((0.55, 3.45));
    b.station.length_m = 4.0;
}

/// Bars across the lane, to crouch under.
pub fn bars(b: &mut Builder) {
    let (thick, post) = (0.05, LANE_M / 2.0 + 0.08);
    let mut along = 0.6;
    for bar in 0..3 {
        if bar > 0 {
            along += b.uniform(1.0, 1.4);
        }
        let clear = b.lerp(CLEAR_M.0, CLEAR_M.1) + b.uniform(0.0, 0.03);
        b.obstacle(along, thick, 0.0, 2.0 * post + 0.06, clear, clear + thick);
        for side in [-1.0, 1.0] {
            b.obstacle(along, thick, side * post, 0.06, 0.0, clear);
            b.station.blocks.last_mut().expect("just added").color = Color::srgb(0.2, 0.2, 0.2);
        }
    }
    b.station.length_m = along + thick + 0.6;
}

/// A low and narrow roof, to crouch through.
pub fn tunnel(b: &mut Builder) {
    let (lead, wall) = (0.5, 0.05);
    let clear = b.lerp(CLEAR_M.0, CLEAR_M.1) + b.uniform(0.0, 0.03);
    let (long, half) = (b.lerp(1.0, 2.2), b.lerp(0.8, 0.45));
    b.obstacle(lead, long, 0.0, 2.0 * (half + wall), clear, clear + wall);
    for side in [-1.0, 1.0] {
        b.obstacle(lead, long, side * (half + wall / 2.0), wall, 0.0, clear);
        b.station.blocks.last_mut().expect("just added").color = Color::srgb(0.7, 0.45, 0.3);
    }
    b.station.length_m = long + 2.0 * lead;
}

/// One gap, with a run-up.
pub fn leap(b: &mut Builder) {
    let gap = b.lerp(0.15, 0.45);
    let (run, landing) = (b.uniform(1.8, 2.2), b.uniform(1.0, 1.3));
    b.ground(0.0, 0.35, 0.0, LANE_M, 0.1);
    b.ground(0.35, run, 0.0, LANE_M, 0.2);
    let far = 0.35 + run + gap;
    b.ground(far, landing, 0.0, LANE_M, 0.2);
    b.ground(far + landing, 0.35, 0.0, LANE_M, 0.1);
    b.station.voids.push((0.4, far + landing));
    b.station.length_m = far + landing + 0.35;
}

/// Walls from the left and the right in turn, to go around.
pub fn slalom(b: &mut Builder) {
    let (apart, sway, clear) = (b.lerp(1.6, 1.1), b.lerp(0.12, 0.35), b.lerp(0.55, 0.42));
    let mut side = b.side();
    b.path(0.0, 0.0);
    for wall in 0..5 {
        let along = 0.8 + wall as f32 * apart;
        // From its tip, which is `clear` from the path, to the edge of the lane.
        let tip = clear - sway;
        let wide = LANE_M / 2.0 - tip;
        b.obstacle(
            along - 0.03,
            0.06,
            side * (tip + wide / 2.0),
            wide,
            0.0,
            0.6,
        );
        b.path(along, -side * sway);
        side = -side;
    }
    b.station.length_m = 1.6 + 4.0 * apart;
    b.path(b.station.length_m, 0.0);
}

/// Between two walls, not in the middle of the lane.
pub fn corridor(b: &mut Builder) {
    let (lead, long, wall) = (0.8, 2.5, 0.06);
    let wide = b.lerp(1.0, 0.6);
    let aside = b.uniform(-1.0, 1.0) * b.lerp(0.05, 0.3);
    for side in [-1.0, 1.0] {
        let at = aside + side * (wide + wall) / 2.0;
        b.obstacle(lead, long, at, wall, 0.0, 0.9);
    }
    let length = long + 2.0 * lead;
    for (along, aside) in [
        (0.0, 0.0),
        (lead, aside),
        (lead + long, aside),
        (length, 0.0),
    ] {
        b.path(along, aside);
    }
    b.station.length_m = length;
}
