//! `cargo run --release -- [--course N] [--level 0-1] [--arena NAME[,NAME]] [--network NAME|FILE] [--speed M/S]
//! [--networks FOLDER] [--reload SECONDS] [--again SECONDS] [--vision [MODEL.onnx]] [--headless SECONDS] [--exact] [--film] [--tour] [--goal
//! once|always]`, or `--export
//! FILE --seeds A..B`, or `--exam FILE` (see `examine`), or `--picture FILE.png` of the arena, or `--replay
//! FILE.png|FILE.mp4 --arena NAME --level L --seeds SEED --network NAME` of one try, or `--clip FOLDER` with the
//! same and `[--view side,hand,top] [--around WORDS|--from S --to S] [--frames N] [--film]` for pictures of its
//! moments, or `--dump FILE.json` with the
//! same and `--ticks N` for what a whole-body network got and answered, or `--tiny FILE.bin [--scale S]` for a
//! whole-body network of one layer to try things with.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use engine::camera::{CameraPlugin, Preview};
use engine::prelude::*;
use humanoid::arenas::clip::{Clip, clip};
use humanoid::arenas::export::export;
use humanoid::arenas::picture::picture;
use humanoid::arenas::{Arena, EXAM_SEEDS, exam};
use humanoid::carry::Carrier;
use humanoid::conductor::{CONDUCTOR, Falls, Handover, Unstick};
use humanoid::tasks::{Told, Watch};
use humanoid::vision::{Detector, Found, Sight, VisionPlugin};
use humanoid::{
    Course, Fresh, HEAD, Humanoid, Lane, Networks, Things, begin, follow, humanoid, tiny_network,
};
use objects::{Objects, default_folder};
use robots_gym::{Brain, Legs, Orders};

const DIGITS: [KeyCode; 9] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];

/// How fast it goes when nobody steers (m/s).
#[derive(Resource)]
struct Speed(f32);

/// Pictures per second for the detector. The robot's own computer isn't charged for it.
const VISION_HZ: f32 = 30.0;

/// `--again SECONDS`: it starts the course again that often, and when it last did.
#[derive(Resource)]
struct Again(Option<f32>, f32);

/// What the robot's camera takes.
#[derive(Resource, Clone, Copy)]
struct Eye(PictureFormat);

/// What `drive` last chose, and for which robot; and whether `walk` stands now, before another network takes
/// the legs.
#[derive(Resource, Default)]
struct Used(Option<(Entity, Legs)>, Handover, bool);

#[derive(Component)]
struct Caption;

/// Shows what the robot's camera sees.
#[derive(Component)]
struct Eyes;

fn arg(name: &str) -> Option<String> {
    std::env::args().skip_while(|a| a != name).nth(1)
}

fn number(name: &str, default: f32) -> f32 {
    arg(name).map_or(default, |s| {
        s.parse()
            .unwrap_or_else(|_| panic!("{name} needs a number"))
    })
}

fn or_exit<T>(result: Result<T, String>) -> T {
    result.unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    })
}

/// `--goal once` (the robot is told where the thing and its place are once, and reckons them from then on) or
/// `near` (and once more when it first comes within a metre of each) or `always` (at every step, from the
/// simulator's truth, each wrong by up to 10 cm) or `seen` (as `near`, and its camera says where the thing and
/// the mark are while it has them in view).
fn told() -> Told {
    match arg("--goal").as_deref() {
        None | Some("once") => Told::Once,
        Some("always") => Told::Always,
        Some("near") => Told::Near,
        Some("seen") => Told::Seen,
        Some(other) => or_exit(Err(format!("--goal {other}: once, near, seen or always"))),
    }
}

/// `A..B`, a number for one seed, or `default`.
fn seeds(default: std::ops::Range<u64>) -> std::ops::Range<u64> {
    let Some(seeds) = arg("--seeds") else {
        return default;
    };
    let number = |s: &str| s.parse::<u64>().expect("--seeds needs A..B");
    match seeds.split_once("..") {
        Some((from, to)) => number(from)..number(to),
        None => number(&seeds)..number(&seeds) + 1,
    }
}

/// `--exam FILE [--arena NAME,NAME|all] [--levels 0.5,1] [--seeds A..B] [--network NAME,NAME] [--jobs N]`: each
/// arena is tried alone; `a+b` is a lane of both.
fn examine(file: &str, networks: &Path) {
    let split = |name: &str, default: &str| -> Vec<String> {
        let list = arg(name).unwrap_or_else(|| default.into());
        list.split(',').map(String::from).collect()
    };
    let mut arenas = split("--arena", "all");
    if arenas == ["all"] {
        arenas = exam::all();
    }
    let seeds = seeds(EXAM_SEEDS..EXAM_SEEDS + 20);
    assert!(
        seeds.start >= EXAM_SEEDS,
        "exams have seeds from {EXAM_SEEDS}"
    );
    let mut tries = Vec::new();
    for network in split("--network", "agility") {
        for arena in &arenas {
            for level in split("--levels", "0.5,1") {
                let level = level.parse().expect("--levels needs numbers");
                tries.extend(seeds.clone().map(|seed| exam::Try {
                    arena: arena.clone(),
                    level,
                    seed,
                    network: network.clone(),
                }));
            }
        }
    }
    let (mps, jobs) = (number("--speed", 0.8), number("--jobs", 6.0) as usize);
    let records = or_exit(exam::exam(&tries, networks, mps, told(), jobs));
    let report = exam::report(&records);
    or_exit(std::fs::write(file, &report).map_err(|e| format!("{file}: {e}")));
    let summary = report.split("\"tries\"").next().unwrap_or_default();
    println!("{summary}");
}

fn main() {
    if let Some(file) = arg("--export") {
        let seeds = seeds(0..1000);
        assert!(
            seeds.end <= EXAM_SEEDS,
            "seeds from {EXAM_SEEDS} are for exams"
        );
        or_exit(std::fs::write(&file, export(seeds)).map_err(|e| format!("{file}: {e}")));
        return;
    }
    if let Some(file) = arg("--picture") {
        let names = Course::named(arg("--arena").as_deref());
        let (seed, level) = (number("--course", 5.0) as u64, number("--level", 0.5));
        let arena = or_exit(Arena::new(&names, seed, level));
        or_exit(
            picture(&arena)
                .save(&file)
                .map_err(|e| format!("{file}: {e}")),
        );
        return;
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("networks");
    let folder = arg("--networks").map_or(folder, PathBuf::from);
    if let Some(file) = arg("--replay") {
        let of = exam::Try {
            arena: arg("--arena").unwrap_or_else(|| "hurdles".into()),
            level: number("--level", 0.5),
            seed: seeds(EXAM_SEEDS..EXAM_SEEDS + 1).start,
            network: arg("--network").unwrap_or_else(|| "agility".into()),
        };
        let mps = number("--speed", 0.8);
        let record = or_exit(exam::replay(&of, &folder, mps, told(), Path::new(&file)));
        println!("{}", record.json());
        return;
    }
    if let Some(out) = arg("--clip") {
        let of = exam::Try {
            arena: arg("--arena").unwrap_or_else(|| "hurdles".into()),
            level: number("--level", 0.5),
            seed: seeds(EXAM_SEEDS..EXAM_SEEDS + 1).start,
            network: arg("--network").unwrap_or_else(|| "agility".into()),
        };
        let views = arg("--view").unwrap_or_else(|| "side".into());
        let how = Clip {
            views: views.split(',').map(String::from).collect(),
            from_s: arg("--from").map(|_| number("--from", 0.0)),
            to_s: arg("--to").map(|_| number("--to", 0.0)),
            around: arg("--around"),
            frames: number("--frames", 12.0).max(1.0) as usize,
            film: std::env::args().any(|a| a == "--film"),
        };
        let mps = number("--speed", 0.8);
        let record = or_exit(clip(&of, &folder, mps, told(), Path::new(&out), &how));
        println!("{}", record.json());
        return;
    }
    if let Some(file) = arg("--tiny") {
        let legged = or_exit(humanoid()).legged;
        let (inputs, outputs) = or_exit(exam::whole_size(&legged));
        let bytes = tiny_network(inputs, outputs, number("--scale", 0.0), 0);
        or_exit(std::fs::write(&file, bytes).map_err(|e| format!("{file}: {e}")));
        return;
    }
    if let Some(file) = arg("--dump") {
        let of = exam::Try {
            arena: arg("--arena").unwrap_or_else(|| "warehouse".into()),
            level: number("--level", 0.5),
            seed: seeds(EXAM_SEEDS..EXAM_SEEDS + 1).start,
            network: arg("--network").unwrap_or_else(|| humanoid::WHOLE.into()),
        };
        let ticks = number("--ticks", 50.0) as usize;
        let dump = or_exit(exam::dump(&of, &folder, told(), ticks));
        or_exit(std::fs::write(&file, dump).map_err(|e| format!("{file}: {e}")));
        return;
    }
    if let Some(file) = arg("--exam") {
        return examine(&file, &folder);
    }
    let seed = number("--course", 5.0) as u64;
    let mut networks = Networks::find(&folder);
    let vision = std::env::args().any(|a| a == "--vision");
    if vision {
        networks.pick("lookout");
    }
    if let Some(name) = arg("--network") {
        networks.pick(&name);
    }
    let headless_s = arg("--headless").map(|_| number("--headless", 0.0));
    let mut app = match headless_s {
        Some(_) => headless_app(seed),
        None => App::new(),
    };
    let humanoid = or_exit(humanoid());
    app.insert_resource(networks)
        .insert_resource(told())
        .insert_resource(Fresh::new(&humanoid, number("--reload", 1.0)))
        .insert_resource(humanoid)
        .add_systems(Update, reload)
        .init_resource::<Used>()
        .init_resource::<Down>()
        .insert_resource(Speed(number("--speed", 0.8)))
        .insert_resource(Course {
            seed,
            level: number("--level", 0.5),
            arenas: Course::named(arg("--arena").or(arg("--station")).as_deref()),
        });

    if std::env::args().any(|a| a == "--tour") {
        let arenas = exam::all();
        let mut networks = app.world_mut().resource_mut::<Networks>();
        networks.pick(arg("--network").as_deref().unwrap_or(CONDUCTOR));
        app.world_mut().resource_mut::<Course>().arenas = vec![arenas[0].clone()];
        app.insert_resource(FromTheSide(true, None));
        app.insert_resource(Tour {
            arenas,
            now: 0,
            time_s: 0.0,
            done_s: 0.0,
        });
    }
    if vision {
        app.insert_resource(Things(or_exit(Objects::load(&default_folder()))));
    }

    if let Some(seconds) = headless_s {
        app.add_systems(FixedPreUpdate, (drive, carry, haul).chain());
        app.finish();
        app.cleanup();
        let robot = or_exit(begin(app.world_mut()));
        for step in 1..=(seconds * TIMESTEP_HZ as f32) as usize {
            app.update();
            if step.is_multiple_of(TIMESTEP_HZ as usize) {
                let world = app.world();
                let at = world.get::<Transform>(robot).unwrap().translation;
                let along = world.resource::<Lane>().0.along_aside(at.xz()).0;
                let mode = world.get::<Brain>(robot).unwrap().mode();
                let time_s = step / TIMESTEP_HZ as usize;
                println!("{time_s:4} s  {along:6.2} m along  {mode:?}");
            }
        }
        return;
    }

    let mut picture = PictureFormat {
        width: 64,
        height: 36,
        rate_hz: 30.0,
        samples: 4,
    };
    if vision {
        let model = arg("--vision").filter(|m| !m.starts_with("--"));
        let model = model.unwrap_or_else(|| "artifacts/models/yolo26n.onnx".into());
        let detector = or_exit(Detector::load(Path::new(&model)));
        (picture.width, picture.height) = detector.picture_px();
        picture.rate_hz = VISION_HZ;
        picture.samples = 9;
        app.insert_resource(View::Corner);
        app.add_plugins(VisionPlugin(Mutex::new(Some(detector))));
    } else {
        app.insert_resource(View::Hidden);
    }
    app.insert_resource(Eye(picture));
    // A window steps the simulation by the clock, and its camera takes a picture for each frame drawn: on a busy
    // computer the robot gets fewer pictures than in an exam, and does other things. With `--exact` every frame
    // is one step, as in an exam: what the window shows is then what an exam of that course counts, in slow
    // motion where the computer cannot keep up.
    let exact = std::env::args().any(|a| a == "--exact");
    if exact {
        let step = std::time::Duration::from_secs_f64(1.0 / TIMESTEP_HZ);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(step))
            .insert_resource(Paced(std::time::Instant::now()))
            .add_systems(Last, pace);
    }
    let seed = if exact { 0 } else { seed };
    app.add_plugins((DefaultPlugins, SimPlugin { seed }, ViewerPlugin))
        .add_plugins(CameraPlugin {
            preview: (!vision).then_some((960, 540)),
        })
        .add_systems(Startup, (spawn_eyes, spawn_caption, restart).chain())
        .init_resource::<FromTheSide>()
        .insert_resource(Again(arg("--again").map(|_| number("--again", 0.0)), 0.0))
        .add_systems(PostUpdate, beside.before(TransformSystems::Propagate))
        .add_systems(FixedPreUpdate, (drive, carry, haul).chain())
        .add_systems(Update, (choose, tell, new_course, (resize, look).chain()))
        .run();
}

/// When the last frame of an `--exact` window ended.
#[derive(Resource)]
struct Paced(std::time::Instant);

/// Holds an `--exact` window to the simulation's own pace where the screen draws faster than that.
fn pace(mut last: ResMut<Paced>) {
    let step = std::time::Duration::from_secs_f64(1.0 / TIMESTEP_HZ);
    std::thread::sleep(step.saturating_sub(last.0.elapsed()));
    last.0 = std::time::Instant::now();
}

fn restart(world: &mut World) {
    let robot = or_exit(begin(world));
    world.entity_mut(robot).insert((
        CameraTarget,
        ChaseCamera {
            distance_m: 2.2,
            height_m: 1.0,
        },
    ));
    let picture = world.resource::<Eye>().0;
    let whole = matches!(world.resource::<Networks>().legs(), Legs::Whole(_));
    let films = !whole || std::env::args().any(|a| a == "--film");
    let mut circuit = world.get_mut::<Circuit>(robot).unwrap();
    // A whole-body network learned, and is examined, on a computer that gets no colour pictures: with them the
    // same network does other things. `--film` turns them on for it all the same, to see by its camera (C).
    if films {
        circuit.set_filming(true);
        circuit.set_picture_format(picture);
    }
}

fn spawn_eyes(mut commands: Commands) {
    commands.spawn((
        Eyes,
        // Behind the text and the panels.
        GlobalZIndex(-1),
        ImageNode::default(),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            aspect_ratio: Some(16.0 / 9.0),
            display: Display::None,
            ..default()
        },
    ));
}

/// How large the camera's view is.
#[derive(Resource, Clone, Copy, PartialEq)]
enum View {
    Hidden,
    Corner,
    Full,
}

/// C: the camera's view in the corner, over the whole window or away.
fn resize(
    keys: Res<ButtonInput<KeyCode>>,
    mut view: ResMut<View>,
    mut eyes: Query<&mut Node, With<Eyes>>,
) {
    if keys.just_pressed(KeyCode::KeyC) {
        *view = match *view {
            View::Hidden => View::Corner,
            View::Corner => View::Full,
            View::Full => View::Hidden,
        };
    }
    let Ok(mut node) = eyes.single_mut() else {
        return;
    };
    if view.is_changed() {
        let full = *view == View::Full;
        node.display = if *view == View::Hidden {
            Display::None
        } else {
            Display::Flex
        };
        node.width = Val::Percent(if full { 100.0 } else { 50.0 });
        node.right = Val::Px(if full { 0.0 } else { 8.0 });
        node.bottom = Val::Px(if full { 0.0 } else { 180.0 });
    }
}

/// With a detector, the picture that it got last, with its boxes.
fn look(
    preview: Res<Preview>,
    sight: Option<Res<Sight>>,
    view: Res<View>,
    mut images: ResMut<Assets<Image>>,
    mut eyes: Query<(Entity, &mut ImageNode), With<Eyes>>,
    mut commands: Commands,
) {
    let new = sight
        .as_ref()
        .map_or(preview.is_changed(), |s| s.is_changed());
    let Ok((eyes, mut image)) = eyes.single_mut() else {
        return;
    };
    if *view == View::Hidden || !(new || view.is_changed()) {
        return;
    }
    let (picture, found) = match &sight {
        Some(sight) => match &sight.0 {
            Some((picture, found)) => (picture, &found[..]),
            None => return,
        },
        None => match &preview.0 {
            Some(picture) => (picture, &[][..]),
            None => return,
        },
    };
    let size = Extent3d {
        width: picture.width,
        height: picture.height,
        depth_or_array_layers: 1,
    };
    let pixels = picture.rgb.as_chunks::<3>().0.iter();
    image.image = images.add(Image::new(
        size,
        TextureDimension::D2,
        pixels.flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    ));
    commands.entity(eyes).despawn_related::<Children>();
    commands.entity(eyes).with_children(|eyes| {
        for Found { name, score, at } in found {
            let [left, top, right, bottom] = at.map(|share| 100.0 * share);
            // The same colour for a class every time.
            let hue = name.bytes().fold(7u32, |h, b| h * 31 % 360 + u32::from(b));
            let color = Color::hsl((hue % 360) as f32, 0.9, 0.45);
            eyes.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(left),
                    top: Val::Percent(top),
                    width: Val::Percent(right - left),
                    height: Val::Percent(bottom - top),
                    border: UiRect::all(Val::Px(3.0)),
                    ..default()
                },
                BorderColor::all(color),
            ))
            .with_child((
                Text::new(format!("{name} {:.0}%", 100.0 * score)),
                TextFont {
                    font_size: FontSize::Px(15.0),
                    ..default()
                },
                TextLayout::no_wrap(),
                TextColor(Color::WHITE),
                BackgroundColor(color),
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
            ));
        }
    });
}

/// N: the next course. B: the one before. R: this one again.
fn new_course(world: &mut World) {
    let now = world.resource::<Time>().elapsed_secs();
    let timer = world.resource::<Again>();
    let over = timer.0.is_some_and(|every| now - timer.1 >= every);
    let keys = world.resource::<ButtonInput<KeyCode>>();
    let (mut next, again, back) = (
        keys.just_pressed(KeyCode::KeyN),
        keys.just_pressed(KeyCode::KeyR) || over,
        keys.just_pressed(KeyCode::KeyB),
    );
    if let Some(name) = tour(world, next) {
        world.resource_mut::<Course>().arenas = vec![name];
        next = true;
    }
    if next {
        world.resource_mut::<Course>().seed += 1;
    } else if back {
        let course = &mut world.resource_mut::<Course>().seed;
        *course = course.saturating_sub(1);
    }
    if next || again || back {
        println!("course {}", world.resource::<Course>().seed);
        world.resource_mut::<Again>().1 = now;
        restart(world);
    }
}

/// Whether the window shows the lane from the side instead of from behind the robot, and from where now. O
/// changes it.
#[derive(Resource, Default)]
struct FromTheSide(bool, Option<Vec3>);

/// Puts the window's camera beside the lane and a bit above, so far back that 2 m behind the robot and 4 m ahead
/// fit. The narrower the window, the more it looks along the lane instead of across it, so that the station
/// ahead stays in view.
fn beside(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    lane: Option<Res<Lane>>,
    windows: Query<&bevy::window::Window>,
    robots: Query<&Transform, (With<Brain>, Without<Camera3d>)>,
    mut side: ResMut<FromTheSide>,
    mut cameras: Query<(&mut Transform, &Projection), With<Camera3d>>,
) {
    const SPAN_M: f32 = 6.0;
    const MOST_M: f32 = 7.0;
    if keys.just_pressed(KeyCode::KeyO) {
        side.0 = !side.0;
    }
    let (Some(lane), Ok(window), Ok(robot)) = (lane, windows.single(), robots.single()) else {
        return;
    };
    let Ok((mut camera, projection)) = cameras.single_mut() else {
        return;
    };
    if !side.0 {
        side.1 = None;
        return;
    }
    let half = match projection {
        Projection::Perspective(lens) => (lens.fov / 2.0).tan(),
        _ => 0.41,
    };
    let wide = half * window.width() / window.height().max(1.0);
    // Across the lane it must show the span, and the robot from head to foot.
    let away = (SPAN_M / 2.0 / wide).max(1.3 / half).min(MOST_M);
    let across = (away * wide / (SPAN_M / 2.0)).min(1.0);
    let frame = lane.0.start_pose();
    let (ahead, right) = (frame.rotation * Vec3::NEG_Z, frame.rotation * Vec3::X);
    let along = lane.0.along_aside(robot.translation.xz()).0;
    let floor = lane.0.height_at(robot.translation.xz());
    let focus = frame.translation + ahead * (along + 1.0) + Vec3::Y * (floor + 0.5);
    let from = right * across - ahead * (1.0 - across * across).sqrt();
    let desired = focus + from * away + Vec3::Y * (0.8 + 0.25 * away);
    let blend = 1.0 - (-4.0 * time.delta_secs()).exp();
    // Its own place: the engine's camera pulls behind the robot in every frame.
    let place = side.1.unwrap_or(desired).lerp(desired, blend);
    side.1 = Some(place);
    *camera = Transform::from_translation(place).looking_at(focus, Vec3::Y);
}

/// The falls of this course and what it does when stuck, of this robot.
#[derive(Resource, Default)]
struct Down(Falls, Unstick, Option<Entity>);

/// `--tour`: one arena after another by itself, each for about 15 s.
#[derive(Resource)]
struct Tour {
    arenas: Vec<String>,
    now: usize,
    /// Since this arena began, and since the robot is over its goal or down.
    time_s: f32,
    done_s: f32,
}

/// The arena to go on with, if the tour is on and this one is over or `skip` says so.
fn tour(world: &mut World, skip: bool) -> Option<String> {
    let dt = world.resource::<Time>().delta_secs();
    let lane = world.get_resource::<Lane>()?.0.clone();
    let mut robots = world.query_filtered::<&Transform, With<Brain>>();
    let at = robots.single(world).ok()?;
    let over = lane.along_aside(at.translation.xz()).0 > lane.length_m - 0.3;
    // After a fall it gets up and goes on, until it can't.
    let done = over || world.resource::<Down>().0.lost();
    let mut tour = world.get_resource_mut::<Tour>()?;
    tour.time_s += dt;
    tour.done_s = if done { tour.done_s + dt } else { 0.0 };
    // A long lane gets the time to walk it.
    if !skip && tour.done_s < 2.0 && tour.time_s < (lane.length_m / 0.5).max(15.0) {
        return None;
    }
    tour.now = (tour.now + 1) % tour.arenas.len();
    (tour.time_s, tour.done_s) = (0.0, 0.0);
    Some(tour.arenas[tour.now].clone())
}

/// Networks whose files changed are read again by themselves; F5 reads all of them now.
fn reload(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    time: Res<Time<Real>>,
    humanoid: Res<Humanoid>,
    mut networks: ResMut<Networks>,
    mut fresh: ResMut<Fresh>,
) {
    let all = keys.is_some_and(|keys| keys.just_pressed(KeyCode::F5));
    let networks = networks.bypass_change_detection();
    for line in fresh
        .bypass_change_detection()
        .look(&humanoid, networks, time.elapsed_secs(), all)
    {
        println!("{line}");
    }
}

/// A number key switches to that network. A file that has changed is read again.
fn choose(
    keys: Res<ButtonInput<KeyCode>>,
    mut networks: ResMut<Networks>,
    mut brains: Query<(&Brain, &mut Circuit)>,
    mut used: ResMut<Used>,
) {
    let Some(i) = DIGITS.iter().position(|key| keys.just_pressed(*key)) else {
        return;
    };
    let Some((name, legs)) = networks.all.get(i) else {
        return;
    };
    for (brain, mut circuit) in &mut brains {
        match brain.choose(legs) {
            Ok(()) => {
                circuit.set_depth_format(legs.depth_format());
                info!("switched to {name}")
            }
            Err(error) => {
                error!("{error}");
                return;
            }
        }
    }
    networks.now = i;
    used.0 = None;
}

/// WASD or the arrows, and Q and E sideways; I, J, K and L turn the head while it walks. Without them it follows the lane.
fn drive(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    networks: Res<Networks>,
    speed: Res<Speed>,
    (lane, carrier): (Option<Res<Lane>>, Option<Res<Carrier>>),
    mut robots: Query<(Entity, &Transform, &mut Circuit, &Brain)>,
    mut used: ResMut<Used>,
    mut falls: ResMut<Down>,
) {
    use KeyCode::*;
    let axis = |plus: [KeyCode; 2], minus: [KeyCode; 2]| {
        keys.as_ref().map_or(0.0, |keys| {
            f32::from(keys.any_pressed(plus)) - f32::from(keys.any_pressed(minus))
        })
    };
    let by_hand = [
        speed.0 * axis([KeyW, ArrowUp], [KeyS, ArrowDown]),
        axis([KeyD, ArrowRight], [KeyA, ArrowLeft]),
        0.4 * axis([KeyE; 2], [KeyQ; 2]),
    ];
    let Some(lane) = lane else { return };
    let head = [axis([KeyL; 2], [KeyJ; 2]), axis([KeyI; 2], [KeyK; 2])];
    for (robot, at, mut circuit, brain) in &mut robots {
        let along = lane.0.along_aside(at.translation.xz()).0;
        let (legs, share) = networks.plan(&lane.0, along, speed.0);
        if falls.2 != Some(robot) {
            *falls = Down(Falls::default(), Unstick::default(), Some(robot));
        }
        let down = falls.0.see(brain.mode(), 1.0 / TIMESTEP_HZ as f32);
        if down {
            falls.1 = Unstick::default();
        }
        // With a thing in its hand only the walk bears it, whatever the station.
        let holds = carrier.as_ref().is_some_and(|carrier| carrier.holds());
        let legs = if falls.1.backs() || holds {
            &Legs::Walk
        } else {
            legs
        };
        let Used(before, handover, _) = &mut *used;
        let before = before.as_ref().filter(|u| u.0 == robot).map(|u| &u.1);
        let (legs, stands) = handover.legs(before, legs, holds, 1.0 / TIMESTEP_HZ as f32);
        let legs = &legs;
        used.2 = stands;
        let now = Some((robot, legs.clone()));
        if used.0 != now && brain.choose(legs).is_ok() {
            circuit.set_depth_format(legs.depth_format());
            used.0 = now;
        }
        let speeds = if down || stands {
            [0.0; 3]
        } else if matches!(legs, Legs::Whole(_)) {
            // It stands where its work is, and nothing else may take its legs for that.
            by_hand
        } else if by_hand == [0.0; 3] {
            let speeds = follow(&lane.0, at, share * speed.0);
            falls.1.speeds(speeds, along, 1.0 / TIMESTEP_HZ as f32)
        } else {
            by_hand
        };
        let orders = Orders {
            speeds,
            head: [head[0], if head[1] == 0.0 { HEAD } else { head[1] }],
            ..default()
        };
        circuit.send_command(brain.orders(legs, &orders));
    }
}

/// At a warehouse the carrier says what the arm does, and where to go while it picks up and puts down.
fn carry(world: &mut World) {
    let Some((robot, legs)) = world.resource::<Used>().0.clone() else {
        return;
    };
    let Some(mut carrier) = world.remove_resource::<Carrier>() else {
        return;
    };
    if let (Some(at), Some(lane)) = (world.get::<Transform>(robot), world.get_resource::<Lane>()) {
        let along = lane.0.along_aside(at.translation.xz()).0;
        let mps = world.resource::<Speed>().0;
        let share = world.resource::<Networks>().plan(&lane.0, along, mps).1;
        let stands = world.resource::<Used>().2;
        let walk = if stands {
            [0.0; 3]
        } else {
            follow(&lane.0, at, share * mps)
        };
        let orders = carrier.orders(world, robot, walk);
        let command = world.get::<Brain>(robot).map(|b| b.orders(&legs, &orders));
        if let (Some(command), Some(mut circuit)) = (command, world.get_mut::<Circuit>(robot)) {
            circuit.send_command(command);
        }
    }
    world.insert_resource(carrier);
}

/// Watches the things to carry, and tells a network for the whole body where its thing is and where that should
/// go.
fn haul(world: &mut World) {
    let Some((robot, legs)) = world.resource::<Used>().0.clone() else {
        return;
    };
    let Some(mut watch) = world.remove_resource::<Watch>() else {
        return;
    };
    let told = watch.story.len();
    watch.see(world, robot);
    for (at, what) in &watch.story[told..] {
        println!("{at:6.1} s  {what}");
    }
    let goal = watch.goal(world, robot);
    world.insert_resource(watch);
    if !matches!(legs, Legs::Whole(_)) {
        return;
    }
    let orders = Orders { goal, ..default() };
    let command = world.get::<Brain>(robot).map(|b| b.orders(&legs, &orders));
    if let (Some(command), Some(mut circuit)) = (command, world.get_mut::<Circuit>(robot)) {
        circuit.send_command(command);
    }
}

fn spawn_caption(mut commands: Commands) {
    commands.spawn((
        Caption,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(16.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(8.0),
            left: Val::Px(8.0),
            padding: UiRect::all(Val::Px(8.0)),
            ..default()
        },
    ));
}

fn tell(
    networks: Res<Networks>,
    course: Res<Course>,
    brains: Query<&Brain>,
    falls: Res<Down>,
    fresh: Res<Fresh>,
    mut captions: Query<&mut Text, With<Caption>>,
) {
    let (Ok(brain), Ok(mut caption)) = (brains.single(), captions.single_mut()) else {
        return;
    };
    let list = networks.all.iter().take(DIGITS.len()).enumerate();
    let list: Vec<String> = list
        .map(|(i, (name, _))| {
            let mark = if i == networks.now { ">" } else { " " };
            format!("{mark} {} {name}", i + 1)
        })
        .collect();
    let text = format!(
        "{}\n{}\n{}: {:?}, got up {} times, course {} at {}\nWASD, Q, E: steer   IJKL: head   C: its camera\nV: panels   O: from the side   R: again   N: next course   B: the one before   F5: read the networks again",
        list.join("\n"),
        fresh.told,
        course.arenas.join(", "),
        brain.mode(),
        falls.0.ups,
        course.seed,
        course.level,
    );
    caption.set_if_neq(Text(text));
}
