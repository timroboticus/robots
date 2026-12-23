//! The conductor: which network moves the legs, and how fast, for what lies ahead on the lane.

use robots_gym::Legs;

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
    /// Its speed, as a share of the speed asked for.
    pub speed: f32,
    /// It switches so long before it is there (s), and at least so far (m).
    pub early_s: f32,
    pub early_m: f32,
}

/// To add a skill or a network, change a line here.
pub const WAYS: [Way; 6] = [
    Way {
        skill: Skill::Walk,
        networks: &["human", "walk-human"],
        speed: 1.0,
        early_s: 0.0,
        early_m: 0.0,
    },
    Way {
        skill: Skill::Weave,
        networks: &["human", "walk-human"],
        speed: 0.6,
        early_s: 0.5,
        early_m: 0.3,
    },
    // A network that looks down needs its head down before the first edge.
    Way {
        skill: Skill::Terrain,
        networks: &["terrain"],
        speed: 1.0,
        early_s: 0.5,
        early_m: 2.0,
    },
    // It takes about 1.5 s to get down.
    Way {
        skill: Skill::Crouch,
        networks: &["crouch"],
        speed: 0.5,
        early_s: 2.0,
        early_m: 1.0,
    },
    Way {
        skill: Skill::Leap,
        networks: &["leap", "jump", "terrain"],
        speed: 1.25,
        early_s: 0.5,
        early_m: 2.0,
    },
    Way {
        skill: Skill::Balance,
        networks: &["balance", "terrain"],
        speed: 0.75,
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
    let walls = station.blocks.iter().any(|b| b.role == Role::Obstacle);
    // Its arm is busy there, which only the networks that walk have practised.
    if KINDS[station.kind].name == "warehouse" {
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

/// The way for `along` on the lane, when it goes at `mps`: that of the first station that it hasn't left behind
/// and is near enough to. A flat one gives way to the next.
pub fn way_at(lane: &Arena, along: f32, mps: f32) -> &'static Way {
    let way = |skill: Skill| WAYS.iter().find(|w| w.skill == skill).expect("a way each");
    let ahead = lane.stations.iter();
    let ahead = ahead.filter(|(station, from)| along < from + station.length_m + BEHIND_M);
    for (station, from) in ahead {
        let next = way(skill(station));
        if along < from - next.early_m.max(next.early_s * mps) {
            break;
        }
        if next.skill != Skill::Walk {
            return next;
        }
    }
    way(Skill::Walk)
}

/// The network of a way: the first of its files that is among `networks`.
pub fn legs<'a>(networks: &'a Networks, way: &Way) -> &'a Legs {
    let named = |name: &str| networks.all.iter().find(|(n, _)| n == name).map(|(_, l)| l);
    let found = way.networks.iter().find_map(|name| named(name));
    let builtin = match way.skill {
        Skill::Walk | Skill::Weave => &Legs::Walk,
        _ => &Legs::Agility,
    };
    found.unwrap_or(builtin)
}
