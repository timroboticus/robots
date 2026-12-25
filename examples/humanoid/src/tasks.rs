//! What is to be carried on a lane, whoever carries it: a script (`carry`) or a network for the whole body. It
//! watches each thing with the simulator's eyes, tells the robot's goal, and says whether the job is done.

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use engine::prelude::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use robots_gym::{Brain, Goal, Mode};

use crate::arenas::Arena;

/// A thing is lifted once it is this far above where it stood.
const LIFTED_M: f32 = 0.03;
/// It was dropped if it falls this fast with nothing of the robot on it (m/s): a free fall of 1.3 cm.
const FALLS_MPS: f32 = 0.5;
/// The job is done once everything has lain in its place, let go of, for this long.
const RESTS_S: f32 = 1.0;
/// With [`Told::Always`], the most that each place is told wrong.
pub const WRONG_M: f32 = 0.1;
/// With [`Told::Near`], how near a place the robot is told again.
pub const NEAR_M: f32 = 1.0;
/// And how near its place once more: what it reckons over a metre of steps is 7 cm off, and 5 cm count.
pub const AT_M: f32 = 0.6;

/// How the robot gets to know where the thing and its place are.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub enum Told {
    /// Once for each thing, and again after it got up from a fall. From then on it reckons them itself, which
    /// drifts.
    #[default]
    Once,
    /// As `Once`, and once more when it first comes within [`NEAR_M`] of the thing, and of its place: as someone
    /// who is shown the mark when they get to the table. A depth camera does not see a mark.
    Near,
    /// At every step from the simulator's truth, each place wrong by up to [`WRONG_M`], the same for a whole try.
    Always,
}

/// One thing, and what happened to it.
#[derive(Clone, Debug)]
pub struct Task {
    pub thing: Entity,
    /// Its middle in its own frame, and half its size.
    middle: Vec3,
    half: Vec3,
    /// Where its middle stood at first and where it should end, in the world.
    from: Vec3,
    to: Vec3,
    within_m: f32,
    both_hands: bool,
    /// How wrong its place and its goal are told.
    wrong: [Vec3; 2],
    /// Ever [`LIFTED_M`] above where it stood.
    pub lifted: bool,
    /// Ever with both pads of a gripper on it; a thing for two hands, with a finger of each.
    pub gripped: bool,
    /// Ever fallen after it was lifted.
    pub dropped: bool,
}

impl Task {
    fn at(&self, world: &World) -> Vec3 {
        let thing = world.get::<Transform>(self.thing);
        thing.map_or(Vec3::NAN, |t| t.transform_point(self.middle))
    }

    /// How far its middle is from where that should end, level (m).
    pub fn off_m(&self, world: &World) -> f32 {
        (self.at(world) - self.to).with_y(0.0).length()
    }

    /// On what it should stand on, within reach of its mark. It may have fallen over.
    fn there(&self, world: &World) -> bool {
        let up = self.at(world).y - self.to.y;
        self.off_m(world) < self.within_m && -self.half.y - 0.005 < up && up < 0.01
    }
}

/// The things of a lane, one after the other.
#[derive(Resource)]
pub struct Watch {
    pub tasks: Vec<Task>,
    told: Told,
    /// For how long everything has been in its place.
    rests_s: f32,
    /// What the robot was last told, and whether it has been down since.
    goal: Option<(usize, Goal)>,
    was_down: bool,
    /// Whether it has been near the thing and near its place since it was last told.
    neared: [bool; 3],
    /// What happened, in words, and when (s): what the numbers of a try do not say, such as a foot against a
    /// table before the thing was thrown down.
    pub story: Vec<(f32, String)>,
    steps: u32,
    /// What it stands on when it begins: touching that is no news.
    ground: BTreeSet<String>,
    /// Which of its parts touched what, and when last.
    touches: BTreeMap<(String, String), f32>,
    held: Vec<Hold>,
}

/// How the robot has a thing, for the story.
#[derive(Clone, Default)]
struct Hold {
    has: bool,
    /// When it last stopped touching the thing, and how.
    lost: Option<(f32, String)>,
    /// Let go and not yet still.
    down: bool,
}

/// Not touching for this long is letting go (s).
const SLIPS_S: f32 = 0.3;

/// A part that touches the same again within this long is not told twice (s).
const AGAIN_S: f32 = 2.0;
/// While it begins, what it touches is what it stands on (s).
const BEGINS_S: f32 = 0.2;
/// A thing lies still below this speed (m/s).
const STILL_MPS: f32 = 0.02;

impl Watch {
    /// For a lane that was just spawned, if it has something to carry.
    pub fn begin(world: &mut World, lane: &Arena, seed: u64, told: Told) -> Option<Self> {
        let mut trees = world.query::<(Entity, &BodyTree)>();
        let trees: Vec<(Entity, &BodyTree)> = trees.iter(world).collect();
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x77726f6e67);
        let mut wrong = || {
            let way = Vec3::from(std::array::from_fn(|_| rng.random_range(-1.0f32..1.0)));
            way.normalize_or_zero() * rng.random_range(0.0..WRONG_M)
        };
        let mut tasks = Vec::new();
        for (frame, load, mark) in lane.loads() {
            let near = frame.transform_point(load.at);
            let far = |tree: &BodyTree| tree.0.pose.translation.distance(near);
            let named = trees.iter().filter(|(_, tree)| tree.0.name == load.name);
            let (thing, tree) = *named.min_by(|a, b| far(a.1).total_cmp(&far(b.1)))?;
            let (low, high) = match &tree.0.geoms.first()?.shape {
                Shape::Mesh(mesh) => mesh.bounds(),
                Shape::Box(size) => (-*size / 2.0, *size / 2.0),
                _ => return None,
            };
            let (middle, half) = ((low + high) / 2.0, (high - low) / 2.0);
            tasks.push(Task {
                thing,
                // Its entity has no place before the first step.
                from: tree.0.pose.transform_point(middle),
                to: mark + Vec3::Y * half.y,
                middle,
                half,
                within_m: load.within_m,
                both_hands: load.both_hands,
                wrong: [wrong(), wrong()],
                lifted: false,
                gripped: false,
                dropped: false,
            });
        }
        let count = tasks.len();
        (!tasks.is_empty()).then_some(Self {
            tasks,
            told,
            rests_s: 0.0,
            goal: None,
            was_down: false,
            neared: [false; 3],
            story: Vec::new(),
            steps: 0,
            ground: BTreeSet::new(),
            touches: BTreeMap::new(),
            held: vec![Hold::default(); count],
        })
    }

    /// What a tree or a static shape is called.
    fn called(world: &World, entity: Entity) -> String {
        let tree = world
            .get::<BodyTree>(entity)
            .map(|tree| tree.0.name.clone());
        let name = tree.or_else(|| world.get::<Name>(entity).map(|name| name.to_string()));
        name.unwrap_or_else(|| "something".into())
    }

    /// Adds to the story which parts of the robot newly touch what, other than what it stands on.
    fn tell_touches(&mut self, world: &World, robot: Entity, now: f32) {
        let Some(bodies) = world.get::<TreeBodies>(robot) else {
            return;
        };
        let things: Vec<Entity> = self.tasks.iter().map(|task| task.thing).collect();
        for (link, other) in world.resource::<Physics>().bodies_touching(robot) {
            let part = bodies.0.iter().find(|(_, body)| **body == link);
            let Some((part, _)) = part else { continue };
            let other = match things.iter().position(|thing| *thing == other) {
                Some(_) => continue,
                None => Self::called(world, other),
            };
            if now < BEGINS_S {
                self.ground.insert(other);
                continue;
            }
            if self.ground.contains(&other) {
                continue;
            }
            let last = self.touches.insert((part.clone(), other.clone()), now);
            if last.is_none_or(|last| now - last > AGAIN_S) {
                self.story.push((now, format!("{part} touches {other}")));
            }
        }
    }

    /// The story as JSON: a list of `[seconds, "what"]`.
    pub fn story_json(&self) -> String {
        let told = self
            .story
            .iter()
            .map(|(at, what)| format!(r#"[{at:.2},"{what}"]"#));
        told.collect::<Vec<_>>().join(",")
    }

    /// Looks at every thing. Call it once for each step of the simulation.
    pub fn see(&mut self, world: &World, robot: Entity) {
        let brain = world.get::<Brain>(robot);
        let hands = brain.and_then(Brain::hands);
        let physics = world.resource::<Physics>();
        let now = self.steps as f32 / TIMESTEP_HZ as f32;
        self.steps += 1;
        self.tell_touches(world, robot, now);
        let down = brain.is_some_and(|b| matches!(b.mode(), Mode::Fallen | Mode::GettingUp));
        if down && !self.was_down && self.story.last().is_none_or(|(_, last)| last != "falls") {
            self.story.push((now, "falls".into()));
        }
        for (task, held) in self.tasks.iter_mut().zip(&mut self.held) {
            let touched = physics.touching(task.thing).any(|other| other == robot);
            let (was_gripped, was_lifted) = (task.gripped, task.lifted);
            let speed = physics
                .body_velocity(task.thing)
                .map_or(Vec3::ZERO, |(speed, _)| speed);
            let (off, up) = (task.off_m(world), task.at(world).y - task.to.y);
            // Fingers that slip on and off within a moment are one touch.
            if touched {
                if !held.has {
                    self.story.push((now, "touches the thing".into()));
                }
                (held.has, held.lost, held.down) = (true, None, false);
            } else if held.has {
                let (since, _) = held.lost.get_or_insert_with(|| {
                    let how = format!(
                        "lets go of it {up:.2} m above the mark's height, {off:.2} m from the mark, at {:.1} m/s",
                        speed.length()
                    );
                    (now, how)
                });
                if now - *since > SLIPS_S {
                    self.story.extend(held.lost.take());
                    (held.has, held.down) = (false, true);
                }
            } else if held.down && speed.length() < STILL_MPS {
                let on = physics
                    .touching(task.thing)
                    .map(|other| Self::called(world, other));
                let on = on.collect::<Vec<_>>().join(" and ");
                self.story.push((
                    now,
                    format!("it lies still on {on}, {off:.2} m from the mark"),
                ));
                held.down = false;
            }
            let fingers = hands.and_then(|h| h.touching(world, robot, task.thing));
            let fingers = fingers.unwrap_or_default();
            task.gripped |= if task.both_hands {
                fingers.len() == 2 && fingers.iter().all(|f| f[0] || f[1])
            } else {
                fingers.iter().any(|f| f[0] && f[1])
            };
            task.lifted |= task.at(world).y > task.from.y + LIFTED_M;
            let falls = physics
                .body_velocity(task.thing)
                .is_some_and(|(speed, _)| speed.y < -FALLS_MPS);
            task.dropped |= task.lifted && falls && !touched;
            if task.gripped && !was_gripped {
                self.story.push((now, "grips it".into()));
            }
            if task.lifted && !was_lifted {
                self.story.push((now, "lifts it".into()));
            }
        }
        let rests = self.tasks.iter().all(|task| {
            let touched = physics.touching(task.thing).any(|other| other == robot);
            task.there(world) && !touched
        });
        self.rests_s = if rests {
            self.rests_s + 1.0 / TIMESTEP_HZ as f32
        } else {
            0.0
        };
        self.was_down |= brain.is_some_and(|b| matches!(b.mode(), Mode::Fallen | Mode::GettingUp));
    }

    /// Whether every thing lies within reach of its mark on what it should stand on, let go of.
    pub fn placed(&self) -> bool {
        self.rests_s >= RESTS_S
    }

    /// Where the first thing that is not in its place and its place really are, as [`Watch::goal`] tells them, and
    /// whether the robot touches the thing.
    pub fn truth(&self, world: &World, robot: Entity) -> Option<(Goal, bool)> {
        let trunk = world.get::<Transform>(robot)?;
        let open = self.tasks.iter().position(|task| !task.there(world));
        let task = &self.tasks[open.unwrap_or(self.tasks.len() - 1)];
        let physics = world.resource::<Physics>();
        let goal = Goal {
            thing_m: Goal::from_trunk(trunk, task.at(world)),
            place_m: Goal::from_trunk(trunk, task.to),
        };
        Some((goal, physics.touching(task.thing).any(|o| o == robot)))
    }

    /// What to tell a whole-body network now: the first thing that is not in its place, and where that is.
    pub fn goal(&mut self, world: &World, robot: Entity) -> Option<Goal> {
        let trunk = world.get::<Transform>(robot)?;
        let open = self.tasks.iter().position(|task| !task.there(world));
        let now = open.unwrap_or(self.tasks.len() - 1);
        let task = &self.tasks[now];
        // Before the first step nothing has its place yet.
        world.resource::<Physics>().body_velocity(task.thing)?;
        let truth = |wrong: [Vec3; 2]| Goal {
            thing_m: Goal::from_trunk(trunk, task.at(world) + wrong[0]),
            place_m: Goal::from_trunk(trunk, task.to + wrong[1]),
        };
        if self.told == Told::Always {
            return Some(truth(task.wrong));
        }
        let up = world.get::<Brain>(robot)?.mode() == Mode::Whole;
        let level = |to: Vec3| (to - trunk.translation).with_y(0.0).length();
        let (thing, place) = (level(task.at(world)), level(task.to));
        let near = [thing < NEAR_M, place < NEAR_M, place < AT_M];
        let nearer = self.told == Told::Near && (0..3).any(|i| near[i] && !self.neared[i]);
        let again = (self.was_down && up) || nearer;
        match self.goal {
            Some((told, goal)) if told == now && !again => Some(goal),
            _ => {
                self.neared = near;
                self.was_down &= !up;
                let goal = truth([Vec3::ZERO; 2]);
                self.goal = Some((now, goal));
                Some(goal)
            }
        }
    }

    /// For the record of a try: of each thing whether it was lifted, gripped and dropped, how far it ended from
    /// its mark and whether it is in its place.
    pub fn json(&self, world: &World) -> String {
        let things = self.tasks.iter().map(|task| {
            format!(
                r#"{{"lifted":{},"gripped":{},"dropped":{},"off":{:.3},"there":{}}}"#,
                task.lifted,
                task.gripped,
                task.dropped,
                task.off_m(world),
                task.there(world)
            )
        });
        things.collect::<Vec<_>>().join(",")
    }
}
