//! A picture of an arena without a window or a graphics card: its boxes drawn from the right of the lane and
//! above, the lane from left to right, in rows if it is long. For looking at what a generator made.

use bevy::prelude::*;
use engine::prelude::*;
use image::{Rgb, RgbImage};

use super::{Arena, LANE_M};

/// Of the lane in a row (m), and points of the picture for a metre.
const ROW_M: f32 = 12.0;
const PX_PER_M: f32 = 110.0;
/// Drawn finer by this, then shrunk, for smooth edges.
const FINER: u32 = 2;
/// Beside the lane and above the floor that a row shows (m).
const BESIDE_M: f32 = 1.5;
const ABOVE_M: f32 = 1.9;
/// How far a metre to the left moves a point right and up in the picture.
const SLANT: Vec2 = Vec2::new(0.4, 0.45);
const MARGIN_M: f32 = 0.7;
const FLOOR: [f32; 3] = [0.35, 0.37, 0.33];
const SKY: [f32; 3] = [0.93, 0.94, 0.96];

struct Canvas {
    image: Vec<[f32; 3]>,
    depth: Vec<f32>,
    size: (u32, u32),
    /// Along the lane at the left of the row drawn now, and its top in the picture.
    from: f32,
    top: f32,
    row_px: f32,
}

impl Canvas {
    /// A place in the lane's frame (to the right, up, back) in the picture, and how near it is.
    fn see(&self, at: Vec3) -> Vec3 {
        let (along, aside, up) = (-at.z, at.x, at.y);
        let scale = PX_PER_M * FINER as f32;
        let x = (along - self.from + MARGIN_M - SLANT.x * (aside - BESIDE_M)) * scale;
        let rise = up - SLANT.y * (aside + BESIDE_M);
        let y = self.top + self.row_px - (rise + 2.0 * SLANT.y * BESIDE_M + 0.1) * scale;
        Vec3::new(x, y, aside - SLANT.x * along + SLANT.y * up)
    }

    fn triangle(&mut self, corners: [Vec3; 3], color: [f32; 3]) {
        let [a, b, c] = corners.map(|corner| self.see(corner));
        let area = (b - a).xy().perp_dot((c - a).xy());
        if area.abs() < 1e-6 {
            return;
        }
        let low = a.min(b).min(c).max(Vec3::new(0.0, self.top, f32::MIN));
        let high = a.max(b).max(c).min(Vec3::new(
            self.size.0 as f32 - 1.0,
            self.top + self.row_px - 1.0,
            f32::MAX,
        ));
        for y in low.y as u32..=high.y.max(0.0) as u32 {
            for x in low.x as u32..=high.x.max(0.0) as u32 {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let wa = (b.xy() - p).perp_dot(c.xy() - p) / area;
                let wb = (c.xy() - p).perp_dot(a.xy() - p) / area;
                let wc = 1.0 - wa - wb;
                if wa < 0.0 || wb < 0.0 || wc < 0.0 {
                    continue;
                }
                let near = wa * a.z + wb * b.z + wc * c.z;
                let i = (y * self.size.0 + x) as usize;
                if i < self.depth.len() && near > self.depth[i] {
                    self.depth[i] = near;
                    self.image[i] = color;
                }
            }
        }
    }

    /// A box, its sides lit from above and from the right.
    fn solid(&mut self, pose: &Transform, size: Vec3, color: Color) {
        let color = color.to_srgba();
        for axis in 0..3 {
            for side in [-1.0, 1.0] {
                let normal = pose.rotation * (side * Vec3::AXES[axis]);
                let light = 0.62 + 0.38 * normal.y.max(0.0) + 0.16 * normal.x - 0.1 * normal.z;
                let lit = [color.red, color.green, color.blue].map(|c| (c * light).min(1.0));
                let (u, v) = (Vec3::AXES[(axis + 1) % 3], Vec3::AXES[(axis + 2) % 3]);
                let corner = |su: f32, sv: f32| {
                    pose.transform_point((side * Vec3::AXES[axis] + su * u + sv * v) * size / 2.0)
                };
                let corners = [
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ];
                self.triangle([corners[0], corners[1], corners[2]], lit);
                self.triangle([corners[0], corners[2], corners[3]], lit);
            }
        }
    }
}

/// The shapes of a thing that moves, as boxes where it is spawned.
fn loose(body: &BodyDef, frame: &Transform, boxes: &mut Vec<(Transform, Vec3, Color)>) {
    let mut pose = *frame * body.pose;
    if let JointDef::Hinge {
        axis, start_rad, ..
    } = body.joint
    {
        pose = pose * Transform::from_rotation(Quat::from_axis_angle(axis, start_rad));
    }
    for geom in &body.geoms {
        let size = match geom.shape {
            Shape::Box(size) => size,
            Shape::Cylinder { radius, length } => Vec3::new(2.0 * radius, length, 2.0 * radius),
            Shape::Sphere(radius) => Vec3::splat(2.0 * radius),
            _ => continue,
        };
        boxes.push((pose * geom.pose, size, geom.color));
    }
    for child in &body.children {
        loose(child, &pose, boxes);
    }
}

/// The arena with something of the robot's size at its start.
pub fn picture(arena: &Arena) -> RgbImage {
    let back = Transform::from_matrix(Mat4::from(arena.start_pose().compute_affine().inverse()));
    let mut boxes: Vec<(Transform, Vec3, Color)> = Vec::new();
    let paint = |along: f32, long: f32, aside: f32, wide: f32, high: f32, rgb: [f32; 3]| {
        let pose = Transform::from_xyz(aside, high / 2.0, -(along + long / 2.0));
        (
            pose,
            Vec3::new(wide, high, long),
            Color::srgb_from_array(rgb),
        )
    };
    let whole = arena.length_m + 2.0 * MARGIN_M;
    boxes.push(paint(-MARGIN_M, whole, 0.0, 2.0 * BESIDE_M, 0.0005, FLOOR));
    for side in [-1.0, 1.0] {
        let edge = side * (LANE_M / 2.0 + 0.02);
        boxes.push(paint(
            0.0,
            arena.length_m,
            edge,
            0.03,
            0.002,
            [0.8, 0.8, 0.75],
        ));
    }
    for (station, from) in &arena.stations {
        for (a, b) in &station.voids {
            boxes.push(paint(from + a, b - a, 0.0, LANE_M, 0.001, [0.5, 0.3, 0.28]));
        }
        let frame = back * arena.frame(*from);
        for body in &station.loose {
            loose(body, &frame, &mut boxes);
        }
    }
    boxes.extend(arena.blocks().map(|b| (back * b.pose, b.size, b.color)));
    // The path, on whatever is below it.
    let turn = Quat::from_rotation_y(arena.heading);
    for step in 0..(arena.length_m / 0.08) as usize {
        let along = step as f32 * 0.08;
        let aside = arena.path_at(along).0;
        let high = arena.height_at(arena.start + (turn * Vec3::new(aside, 0.0, -along)).xz());
        let dot = paint(along, 0.035, aside, 0.035, 0.004, [0.1, 0.1, 0.1]);
        let pose = dot.0.with_translation(dot.0.translation + Vec3::Y * high);
        boxes.push((pose, dot.1, dot.2));
    }
    let robot = Color::srgb(0.95, 0.5, 0.1);
    for (wide, high, deep, middle) in [
        (0.26, 0.5, 0.14, 0.25),
        (0.32, 0.36, 0.18, 0.68),
        (0.15, 0.14, 0.15, 0.93),
    ] {
        let pose = Transform::from_xyz(0.0, middle, 0.0);
        boxes.push((pose, Vec3::new(wide, high, deep), robot));
    }
    let goal = Color::srgb(0.95, 0.8, 0.1);
    for side in [-1.0, 1.0] {
        let pose = Transform::from_xyz(side * (LANE_M / 2.0 + 0.1), 0.5, -arena.length_m);
        boxes.push((pose, Vec3::new(0.06, 1.0, 0.06), goal));
    }

    let rows = (arena.length_m / ROW_M).ceil().max(1.0) as u32;
    let scale = PX_PER_M * FINER as f32;
    let shown = arena.length_m.min(ROW_M) + 2.0 * MARGIN_M + 2.0 * SLANT.x * BESIDE_M;
    let row_px = ((ABOVE_M + 2.0 * SLANT.y * BESIDE_M + 0.2) * scale).ceil();
    let size = ((shown * scale) as u32, row_px as u32 * rows);
    let mut canvas = Canvas {
        image: vec![SKY; (size.0 * size.1) as usize],
        depth: vec![f32::MIN; (size.0 * size.1) as usize],
        size,
        from: 0.0,
        top: 0.0,
        row_px,
    };
    for row in 0..rows {
        (canvas.from, canvas.top) = (row as f32 * ROW_M, row as f32 * row_px);
        let row_from = canvas.from;
        let near = |pose: &Transform, size: Vec3| {
            let reach = size.length() / 2.0 + MARGIN_M + 1.5;
            (-pose.translation.z - row_from - ROW_M / 2.0).abs() < ROW_M / 2.0 + reach
        };
        for (pose, size, color) in boxes.iter().filter(|b| near(&b.0, b.1)) {
            // Long ones row by row, or the next row would show their far end too.
            let from = canvas.from - MARGIN_M;
            let (start, end) = (
                -pose.translation.z - size.z / 2.0,
                -pose.translation.z + size.z / 2.0,
            );
            if pose.rotation == Quat::IDENTITY && size.z > ROW_M / 2.0 {
                let (a, b) = (start.max(from), end.min(from + ROW_M + 2.0 * MARGIN_M));
                if b > a {
                    let pose = pose.with_translation(pose.translation.with_z(-(a + b) / 2.0));
                    canvas.solid(&pose, size.with_z(b - a), *color);
                }
            } else {
                canvas.solid(pose, *size, *color);
            }
        }
    }
    RgbImage::from_fn(size.0 / FINER, size.1 / FINER, |x, y| {
        let mut sum = [0.0; 3];
        for (dx, dy) in (0..FINER).flat_map(|dx| (0..FINER).map(move |dy| (dx, dy))) {
            let i = ((y * FINER + dy) * size.0 + x * FINER + dx) as usize;
            for (sum, part) in sum.iter_mut().zip(canvas.image[i]) {
                *sum += part / (FINER * FINER) as f32;
            }
        }
        Rgb(sum.map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8))
    })
}
