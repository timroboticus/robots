//! The conductor: which network moves the legs, and how fast, for what lies ahead on the lane; and what to do when
//! it is stuck.

use robots_gym::{Legs, Mode};

use crate::Networks;
use crate::arenas::{Arena, Gait, KINDS, Role, Station};

/// Choose it as a network, and the conductor chooses for you.
pub const CONDUCTOR: &str = "conductor";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skill {
    /// On a flat floor.
    Walk,
    /// Between walls and posts on a flat floor.
    Weave,
    /// Over steps, edges and slopes.
    Terrain,
    Crouch,
    Leap,
    Balance,
}

pub struct Way {
    pub skill: Skill,
    /// Files in the folder of networks, without `.bin`: the first that is there. Then `walk` for a flat floor,
    /// and `agility` for the rest.
    pub networks: &'static [&'static str],
    /// Its speed with one of `networks`, as a share of the speed asked for.
    pub speed: f32,
    /// The network while none of them is there, and its speed. Measured: no arena may go worse than with
    /// `agility` alone, which stops in front of walls when asked for less than 0.5 m/s.
    pub without: (Legs, f32),
    /// It switches so long before the station's first edge or bar (s), and at least so far (m).
    pub early_s: f32,
    pub early_m: f32,
}

/// To add a skill or a network, change a line here.
pub const WAYS: [Way; 6] = [
    Way {
        skill: Skill::Walk,
        networks: &["human", "walk-human"],
        speed: 1.0,
        without: (Legs::Agility, 1.0),
        early_s: 0.0,
        early_m: 0.0,
    },
    Way {
        skill: Skill::Weave,
        networks: &["human", "walk-human"],
        speed: 0.6,
        without: (Legs::Walk, 0.6),
        early_s: 0.5,
        early_m: 0.3,
    },
    // A network that looks down needs its head down before the first edge.
    Way {
        skill: Skill::Terrain,
        networks: &["terrain"],
        speed: 1.0,
        without: (Legs::Agility, 1.0),
        early_s: 0.5,
        early_m: 2.0,
    },
    // It takes about 1.5 s to get down.
    Way {
        skill: Skill::Crouch,
        networks: &["crouch"],
        speed: 0.5,
        without: (Legs::Agility, 1.0),
        early_s: 2.0,
        early_m: 1.0,
    },
    // The network that leaps has the whole station, at 1.0 m/s: alone it passed 19 and 18 of 20 at levels 0.5
    // and 1; with `terrain` for the steps before and behind the gap, 15 and 12.
    Way {
        skill: Skill::Leap,
        networks: &["leap", "jump", "terrain"],
        speed: 1.25,
        without: (Legs::Agility, 1.0),
        early_s: 0.5,
        early_m: 1.0,
    },
    Way {
        skill: Skill::Balance,
        // `terrain` on the zigzag: 10 of 20 at 0.5 m/s, 7 at 0.8, 0 at 1.1; the beam goes at any.
        networks: &["balance", "terrain"],
        speed: 0.625,
        without: (Legs::Agility, 0.75),
        early_s: 0.5,
        early_m: 2.0,
    },
];

/// It keeps the way of a station until it is so far behind it (m).
const BEHIND_M: f32 = 0.4;

/// What a station asks for.
pub fn skill(station: &Station) -> Skill {
    let even = |station: &Station| {
        let low = |b: &crate::arenas::Block| b.pose.translation.y + b.size.y / 2.0 < 0.015;
        let ground = &mut station.blocks.iter().filter(|b| b.role == Role::Ground);
        station.loose.is_empty() && ground.all(low)
    };
    // Higher than a mat.
    let wall = |b: &crate::arenas::Block| b.role == Role::Obstacle && b.size.y > 0.1;
    let walls = station.blocks.iter().any(wall);
    if TABLES.contains(&KINDS[station.kind].name) {
        return Skill::Walk;
    }
    match KINDS[station.kind].gait {
        Gait::Crouch => Skill::Crouch,
        Gait::Leap => Skill::Leap,
        Gait::Balance => Skill::Balance,
        Gait::Walk if !even(station) => Skill::Terrain,
        Gait::Walk if walls => Skill::Weave,
        Gait::Walk => Skill::Walk,
    }
}

/// The station that decides `along` on the lane, when it goes at `mps`, and the skill for it: the first that it
/// hasn't left behind and is near enough to. A flat one gives way to the next. Near enough counts from the
/// station's first edge or bar.
fn station_at(lane: &Arena, along: f32, mps: f32) -> Option<(&Station, Skill)> {
    let early = |way: &Way| way.early_m.max(way.early_s * mps);
    let ahead = lane.stations.iter();
    // Walls end where their station ends: what comes next needs every metre before its first edge.
    let behind = |station: &Station| match skill(station) {
        Skill::Weave => 0.0,
        _ => BEHIND_M,
    };
    let ahead = ahead.filter(|(station, from)| along < from + station.length_m + behind(station));
    for (station, from) in ahead {
        let wants = skill(station);
        if along < from + station.first_edge_m() - early(way(wants)) {
            break;
        }
        if wants != Skill::Walk {
            return Some((station, wants));
        }
    }
    // One for walking still has its name.
    let here = &lane.station_at(along).0;
    (skill(here) == Skill::Walk).then_some((here, Skill::Walk))
}

fn way(skill: Skill) -> &'static Way {
    WAYS.iter().find(|w| w.skill == skill).expect("a way each")
}

pub fn way_at(lane: &Arena, along: f32, mps: f32) -> &'static Way {
    way(station_at(lane, along, mps).map_or(Skill::Walk, |s| s.1))
}

/// Stations where `agility` standing in does better at another share of the speed than its way says. Measured
/// at 0.4 to 1.2 m/s on 40 courses each, with seeds that the exam doesn't use: zigzag 33 passed at 0.4 m/s and
/// 12 at 0.8 (`walk` 20).
const PACES: [(&str, Legs, f32); 1] = [("zigzag", Legs::Agility, 0.5)];

/// Their tables are no walls to weave between, and `walk` has the whole station: it bears the arm held out, and
/// changing to it and back between the tables cost falls (warehouse 14 of 20 passed, 19 with `walk` throughout).
const TABLES: [&str; 3] = ["warehouse", "pickup", "dropoff"];

/// Stations that go better with another network than their skill's, when that one is there, and its share of
/// the speed. Ice, passed of 20 at 0.4 m/s: `agility` 15, `terrain` 11, `walk` 10. Bags: it runs through before
/// they swing far, `terrain` passed 40 of 40 at 1.4 m/s, 11 at 1.1 and 3 of 20 at 0.8. Corridor: `terrain` 18 of
/// 20 at 0.8 m/s, `walk` 15. Not the slalom: there `terrain` taking over from `agility` passed 29 of 40, `walk`
/// 40.
const BETTER: [(&str, &str, f32); 3] = [
    ("ice", "agility", 0.5),
    ("bags", "terrain", 1.75),
    ("corridor", "terrain", 1.0),
];

/// The network of a way and its share of the speed: the first of its files that is among `networks`.
pub fn legs<'a>(networks: &'a Networks, way: &'a Way) -> (&'a Legs, f32) {
    let named = |name: &str| networks.all.iter().find(|(n, _)| n == name).map(|(_, l)| l);
    let found = way.networks.iter().find_map(|name| named(name));
    found.map_or((&way.without.0, way.without.1), |legs| (legs, way.speed))
}

/// The network and the share of the speed for `along` on the lane at `mps`.
pub fn plan<'a>(networks: &'a Networks, lane: &Arena, along: f32, mps: f32) -> (&'a Legs, f32) {
    let station = station_at(lane, along, mps);
    let way = way(station.map_or(Skill::Walk, |s| s.1));
    let (legs, share) = legs(networks, way);
    let name = station.map_or("", |s| KINDS[s.0.kind].name);
    if TABLES.contains(&name) {
        return (&Legs::Walk, 1.0);
    }
    let better = BETTER.iter().find(|(n, _, _)| *n == name);
    let better = better.and_then(|(_, network, share)| {
        let found = networks.all.iter().find(|(n, _)| n == network);
        found.map(|(_, legs)| (legs, *share))
    });
    if let Some(better) = better {
        return better;
    }
    match PACES.iter().find(|(n, _, _)| *n == name) {
        Some((_, stand_in, share)) if std::ptr::eq(legs, &way.without.0) => (stand_in, *share),
        _ => (legs, share),
    }
}

/// `walk` gives the legs to another network at a stand, for so long (s), and takes them at one: taking over in
/// its stride, `agility` fell soon after, and so did `walk` (7 of 24 playgrounds ended where a warehouse began). Of 64 tries on lanes with a corridor or a slalom before hurdles, boxes or kerbs 15 passed,
/// and 52 with the stand (and the walls ending with their station).
const STAND_S: f32 = 0.8;

#[derive(Default)]
pub struct Handover {
    stood_s: f32,
}

impl Handover {
    /// The network for now, when `used` moves the legs and `next` is wanted, and whether to stand. `walk` takes
    /// over at a stand too, unless it must `at_once`: for an arm that is already out.
    pub fn legs(
        &mut self,
        used: Option<&Legs>,
        next: &Legs,
        at_once: bool,
        dt: f32,
    ) -> (Legs, bool) {
        let walk = |legs: &Legs| legs == &Legs::Walk;
        let used = used.filter(|used| *used != next && (walk(used) || walk(next)) && !at_once);
        let Some(used) = used else {
            self.stood_s = 0.0;
            return (next.clone(), false);
        };
        self.stood_s += dt;
        if self.stood_s < STAND_S {
            (used.clone(), true)
        } else {
            (next.clone(), false)
        }
    }
}

/// Stuck is asked for more than this (m/s) and slower than that for so long (s).
const ASKED_MPS: f32 = 0.2;
const STILL_MPS: f32 = 0.05;
const STUCK_S: f32 = 2.0;
/// It then steps back this fast for so long, and tries again so often.
const BACK_MPS: f32 = 0.15;
const BACK_S: f32 = 2.0;
const TRIES: u32 = 2;

/// How often it gets up in a course before it gives up, and how long it may lie (s).
pub const MOST_UPS: u32 = 3;
const DOWN_S: f32 = 20.0;

/// Follows the falls of a course. The robot's own program lies still, gets up with its network and stands; the
/// conductor waits for that and goes on from where the robot is.
#[derive(Default)]
pub struct Falls {
    down: bool,
    down_s: f32,
    pub fell: bool,
    /// How often it stood again.
    pub ups: u32,
}

impl Falls {
    /// Whether it is down in this `mode`, `dt` after the last call.
    pub fn see(&mut self, mode: Mode, dt: f32) -> bool {
        let down = matches!(mode, Mode::Fallen | Mode::GettingUp);
        if down {
            self.fell = true;
            self.down_s += dt;
        } else {
            self.ups += u32::from(self.down);
            self.down_s = 0.0;
        }
        self.down = down;
        down
    }

    /// Down once too often, or for too long.
    pub fn lost(&self) -> bool {
        self.down && (self.ups >= MOST_UPS || self.down_s > DOWN_S)
    }
}

/// Notices that the robot pushes against something without getting on, so that no motor burns: it steps back
/// and tries again, and after two tries it stands.
#[derive(Default)]
pub struct Unstick {
    still_s: f32,
    back_s: f32,
    tries: u32,
    /// Where along the lane it was at the start of this half second, and how much of it is over.
    from: Option<f32>,
    window_s: f32,
}

impl Unstick {
    /// While it steps back: with the network that walks, since `agility` falls when asked to go back.
    pub fn backs(&self) -> bool {
        self.back_s > 0.0 && !self.gave_up()
    }

    pub fn gave_up(&self) -> bool {
        self.tries > TRIES
    }

    /// The speeds to command instead of `speeds`, `dt` after the last call, `along` the lane now.
    pub fn speeds(&mut self, speeds: [f32; 3], along: f32, dt: f32) -> [f32; 3] {
        if self.gave_up() {
            return [0.0; 3];
        }
        if self.back_s > 0.0 {
            self.back_s -= dt;
            self.from = None;
            return [-BACK_MPS, 0.0, 0.0];
        }
        // Over half a second, since a body that walks on the spot sways faster than it is stuck.
        let from = *self.from.get_or_insert(along);
        self.window_s += dt;
        if self.window_s >= 0.5 {
            let stuck = speeds[0] > ASKED_MPS && (along - from).abs() < STILL_MPS * self.window_s;
            self.still_s = if stuck {
                self.still_s + self.window_s
            } else {
                0.0
            };
            (self.from, self.window_s) = (Some(along), 0.0);
        }
        if self.still_s >= STUCK_S {
            self.still_s = 0.0;
            self.tries += 1;
            self.back_s = BACK_S;
        }
        speeds
    }
}
