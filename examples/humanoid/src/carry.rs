//! The job at a warehouse station, by a script: walk up to the parcel with the left forearm held ahead and the jaw
//! open, close the jaw, lift, back off, carry it along the lane, and put it down on the other table.
//!
//! It knows where the parcel, the tables and its own hand are from the simulator, not from the camera. The legs
//! walk as they always do: the arm stays near the body, where the walking network bears it.

use bevy::prelude::*;
use engine::prelude::*;
use robots_gym::{Brain, Orders};

use crate::arenas::Arena;
use crate::arenas::warehouse::{Layout, PARCEL};
use crate::{Course, HEAD};

/// The left arm with its forearm ahead: the elbow's pitch and roll. The shoulder's pitch sets how high the hand is.
const ELBOW: [f32; 2] = [1.5, -0.26];
const PITCH: std::ops::RangeInclusive<f32> = -1.2..=0.6;
/// How fast the shoulder turns for a hand that is a metre too low (rad/s).
const RAISE: f32 = 5.0;
/// From the trunk to where the hand is then: ahead and to the left.
const HAND_M: Vec2 = Vec2::new(0.28, 0.29);
/// It turns to the table this far from where the hand meets the parcel.
const BEFORE_M: f32 = 0.4;
/// How far it lifts the parcel, and how high over the table it brings it.
const LIFT_M: f32 = 0.08;
const OVER_M: f32 = 0.04;
/// The jaw is this much wider than the parcel on the way to it.
const OPEN_M: f32 = 0.05;
const SQUEEZE_M: f32 = -0.01;
const CARRY_MPS: f32 = 0.4;
/// It turns no faster with the parcel (rad/s): it slips out of a hand that swings.
const TURN: f32 = 0.5;
/// Wide open, to let go of it and not knock it over.
const WIDE_M: f32 = 0.2;
/// Told to walk slower than this, it stays where it is.
const SLOWEST_MPS: f32 = 0.12;
/// It goes on this far after it is told to stop.
const STOPS_M: f32 = 0.03;
/// It gives a step up after this long.
const PATIENCE_S: f32 = 15.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// On the lane, before the first table.
    Come,
    ToParcel,
    Reach,
    Again,
    Grip,
    Lift,
    Away,
    Face,
    Carry,
    ToPlace,
    Over,
    Lower,
    Release,
    Leave,
    Turn,
    Done,
    /// It ran out of patience.
    GaveUp,
}

/// The job of the first warehouse station of a lane.
#[derive(Resource)]
pub struct Carrier {
    layout: Layout,
    /// The station's frame in the world.
    frame: Transform,
    parcel: Entity,
    pub step: Step,
    since_s: f32,
    now_s: f32,
    pitch: f32,
}

/// What it measures: itself, its left hand and the parcel.
struct Seen {
    trunk: Vec3,
    ahead: Vec3,
    hand: Vec3,
    parcel: Vec3,
}

impl Seen {
    fn left(&self) -> Vec3 {
        Vec3::Y.cross(self.ahead)
    }

    /// How far to turn left to face along `way`.
    fn turn_to(&self, way: Vec3) -> f32 {
        let (a, d) = (self.ahead, way);
        f32::atan2(a.z * d.x - a.x * d.z, a.dot(d))
    }

    /// Speeds that bring the trunk to `to`, facing `way` there: it walks up to a place, and steps the rest.
    fn walk_to(&self, to: Vec3, way: Vec3, mps: f32) -> [f32; 3] {
        let off = (to - self.trunk).with_y(0.0);
        if off.length() > 0.35 {
            let turn = self.turn_to(off.normalize());
            let ahead = mps.min(off.length()) * turn.cos().max(0.0);
            return [ahead, -(1.5 * turn).clamp(-TURN, TURN), 0.0];
        }
        let turn = self.turn_to(way);
        [
            (1.5 * off.dot(self.ahead)).clamp(-0.2, 0.2),
            -(1.5 * turn).clamp(-0.5, 0.5),
            -(1.5 * off.dot(self.left())).clamp(-0.15, 0.15),
        ]
    }

    /// Speeds that bring `what` over `to`, about facing `way`, how far it is, and how far to the left. It walks no
    /// slower than it can and steps aside badly, so it turns a little to get in line.
    fn bring(&self, what: Vec3, to: Vec3, way: Vec3) -> ([f32; 3], f32, f32) {
        let off = (to - what).with_y(0.0);
        let (to_go, aside) = (off.dot(self.ahead), off.dot(self.left()));
        let turn = self.turn_to(way) + (2.5 * aside).clamp(-0.35, 0.35);
        let speeds = [
            (1.5 * to_go).clamp(SLOWEST_MPS, 0.2),
            -(1.5 * turn).clamp(-0.4, 0.4),
            -(2.0 * aside).clamp(-0.15, 0.15),
        ];
        (speeds, to_go, aside)
    }
}

impl Carrier {
    /// For a lane that was just spawned, if it has a warehouse.
    pub fn begin(world: &mut World, lane: &Arena, course: &Course) -> Option<Self> {
        let is_one = |(s, _): &&(crate::arenas::Station, f32)| {
            crate::arenas::KINDS[s.kind].name == "warehouse"
        };
        let at = lane.stations.iter().position(|s| is_one(&s))?;
        let from = lane.stations[at].1;
        let mut trees = world.query::<(Entity, &BodyTree)>();
        let (parcel, _) = trees.iter(world).find(|(_, tree)| tree.0.name == PARCEL)?;
        Some(Self {
            // As `Arena::of` seeds its stations.
            layout: Layout::new(course.seed + 7919 * at as u64, lane.level),
            frame: lane.frame(from),
            parcel,
            step: Step::Come,
            since_s: 0.0,
            now_s: 0.0,
            pitch: -0.1,
        })
    }

    fn go(&mut self, step: Step) {
        self.step = step;
        self.since_s = self.now_s;
    }

    /// Whether it is at the tables, where it also stands and walks back.
    pub fn busy(&self) -> bool {
        !matches!(
            self.step,
            Step::Come | Step::Carry | Step::Done | Step::GaveUp
        )
    }

    /// Whether the parcel lies where it should, let go of.
    pub fn placed(&self, world: &World) -> bool {
        let Some(parcel) = world.get::<Transform>(self.parcel) else {
            return false;
        };
        let off = parcel.translation - self.frame.transform_point(self.layout.place);
        self.step == Step::Done && off.with_y(0.0).length() < 0.05 && off.y.abs() < 0.01
    }

    fn see(&self, world: &World, robot: Entity) -> Option<Seen> {
        let trunk = world.get::<Transform>(robot)?;
        let hands = world.get::<Brain>(robot)?.hands()?;
        Some(Seen {
            trunk: trunk.translation,
            ahead: (trunk.rotation * Vec3::NEG_Z).with_y(0.0).normalize(),
            hand: hands.places(world, robot)?[0],
            parcel: world.get::<Transform>(self.parcel)?.translation,
        })
    }

    /// What to tell the robot now. `walk` is what following the lane asks: ahead (m/s), turning right (rad/s) and
    /// to the right (m/s). Call it once for each step of the simulation.
    pub fn orders(&mut self, world: &World, robot: Entity, walk: [f32; 3]) -> Orders {
        let lane = Orders {
            speeds: walk,
            head: [0.0, HEAD],
            ..default()
        };
        self.now_s += 1.0 / TIMESTEP_HZ as f32;
        let (Some(seen), Some(brain)) = (self.see(world, robot), world.get::<Brain>(robot)) else {
            return lane;
        };
        let Some(hands) = brain.hands() else {
            return lane;
        };
        let layout = &self.layout;
        let [from, to] = [layout.parcel, layout.place].map(|p| self.frame.transform_point(p));
        // Each table faces the middle of the lane.
        let [to_first, to_second] = [Vec3::NEG_X, Vec3::X].map(|way| self.frame.rotation * way);
        let stand = |thing: Vec3, way: Vec3, back: f32| {
            let left = Vec3::Y.cross(way);
            (thing - way * (HAND_M.x + back) - left * HAND_M.y).with_y(0.0)
        };
        let here_s = self.now_s - self.since_s;
        let along = -self
            .frame
            .compute_affine()
            .inverse()
            .transform_point3(seen.trunk)
            .z;
        let open = 2.0 * layout.half.x + OPEN_M;

        // What the hand holds or is about to: its own height before it grips, the parcel's after.
        let (mut speeds, jaw, height) = match self.step {
            Step::Come => {
                if along > -layout.parcel.z - 1.0 {
                    self.go(Step::ToParcel);
                }
                return lane;
            }
            Step::Done | Step::GaveUp => return lane,
            Step::ToParcel => {
                let to = stand(from, to_first, BEFORE_M);
                let speeds = seen.walk_to(to, to_first, CARRY_MPS);
                let there = (to - seen.trunk).with_y(0.0).length() < 0.05;
                if there && seen.turn_to(to_first).abs() < 0.1 {
                    self.go(Step::Reach);
                }
                (speeds, open, from.y - seen.hand.y)
            }
            Step::Reach => {
                let (speeds, to_go, aside) = seen.bring(seen.hand, seen.parcel, to_first);
                if to_go < 0.005 {
                    let beside = aside.abs() > OPEN_M / 2.0 - 0.01;
                    self.go(if beside { Step::Again } else { Step::Grip });
                }
                (speeds, open, seen.parcel.y - seen.hand.y)
            }
            // It came up beside the parcel: back, and up to it once more.
            Step::Again => {
                if here_s > 2.0 {
                    self.go(Step::ToParcel);
                }
                ([-0.2, 0.0, 0.0], open, from.y - seen.hand.y)
            }
            Step::Grip => {
                if here_s > 1.0 {
                    self.go(Step::Lift);
                }
                ([0.0; 3], SQUEEZE_M, 0.0)
            }
            Step::Lift => {
                if here_s > 1.0 {
                    self.go(Step::Away);
                }
                ([0.0; 3], SQUEEZE_M, from.y + LIFT_M - seen.parcel.y)
            }
            Step::Away => {
                if here_s > 2.0 {
                    self.go(Step::Face);
                }
                let turn = seen.turn_to(to_first);
                let speeds = [-0.2, -(1.5 * turn).clamp(-0.3, 0.3), 0.0];
                (speeds, SQUEEZE_M, from.y + LIFT_M - seen.parcel.y)
            }
            Step::Carry => {
                if along > -layout.place.z - 0.9 {
                    self.go(Step::ToPlace);
                }
                let slower = (CARRY_MPS / walk[0].abs().max(CARRY_MPS)).min(1.0);
                let speeds = [walk[0] * slower, walk[1], walk[2].clamp(-0.1, 0.1)];
                (speeds, SQUEEZE_M, to.y + OVER_M - seen.parcel.y)
            }
            Step::ToPlace => {
                let at = stand(to, to_second, BEFORE_M);
                let speeds = seen.walk_to(at, to_second, CARRY_MPS);
                let there = (at - seen.trunk).with_y(0.0).length() < 0.05;
                if there && seen.turn_to(to_second).abs() < 0.1 {
                    self.go(Step::Over);
                }
                (speeds, SQUEEZE_M, to.y + OVER_M - seen.parcel.y)
            }
            Step::Over => {
                let (speeds, to_go, _) = seen.bring(seen.parcel, to, to_second);
                if to_go < STOPS_M {
                    self.go(Step::Lower);
                }
                (speeds, SQUEEZE_M, to.y + OVER_M - seen.parcel.y)
            }
            Step::Lower => {
                let over = seen.parcel.y - to.y;
                if over < 0.006 || here_s > 1.5 {
                    self.go(Step::Release);
                }
                ([0.0; 3], SQUEEZE_M, 0.002 - over)
            }
            Step::Release => {
                if here_s > 0.8 {
                    self.go(Step::Leave);
                }
                ([0.0; 3], WIDE_M, 0.0)
            }
            Step::Leave => {
                if here_s > 2.0 {
                    self.go(Step::Turn);
                }
                ([-0.2, 0.0, 0.0], WIDE_M, 0.0)
            }
            // Back to the way of the lane before it follows that again.
            Step::Face | Step::Turn => {
                let turn = seen.turn_to(self.frame.rotation * Vec3::NEG_Z);
                let held = self.step == Step::Face;
                if turn.abs() < 0.3 {
                    self.go(if held { Step::Carry } else { Step::Done });
                }
                let (jaw, height) = if held {
                    (SQUEEZE_M, to.y + OVER_M - seen.parcel.y)
                } else {
                    (WIDE_M, 0.0)
                };
                ([0.0, -(1.5 * turn).clamp(-TURN, TURN), 0.0], jaw, height)
            }
        };
        if self.now_s - self.since_s > PATIENCE_S {
            self.go(Step::GaveUp);
        }
        // While it only holds the arm still, it stands.
        if matches!(self.step, Step::Grip | Step::Release) {
            speeds = [0.0; 3];
        }
        let raise = RAISE * height.clamp(-0.1, 0.1) / TIMESTEP_HZ as f32;
        self.pitch = (self.pitch - raise).clamp(*PITCH.start(), *PITCH.end());
        let mut arms = hands.arm_start_rad.clone();
        (arms[0], arms[3], arms[4]) = (self.pitch, ELBOW[0], ELBOW[1]);
        Orders {
            speeds,
            grippers_m: [jaw, 0.0],
            arms_rad: Some(arms),
            ..lane
        }
    }
}
