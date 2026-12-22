//! `cargo run --release -- [--course N] [--level 0-1] [--station NAME] [--network NAME|FILE] [--speed M/S]
//! [--headless SECONDS]`

use std::path::Path;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use engine::camera::{CameraPlugin, Preview};
use engine::prelude::*;
use humanoid::{Course, Lane, Networks, begin, follow, humanoid};
use robots_gym::Brain;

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

#[derive(Component)]
struct Caption;

/// What the robot's camera sees, over the whole window.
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

fn main() {
    let seed = number("--course", 5.0) as u64;
    let mut networks = Networks::find(&Path::new(env!("CARGO_MANIFEST_DIR")).join("networks"));
    if let Some(name) = arg("--network") {
        networks.pick(&name);
    }
    let headless_s = arg("--headless").map(|_| number("--headless", 0.0));
    let mut app = match headless_s {
        Some(_) => headless_app(seed),
        None => App::new(),
    };
    app.insert_resource(networks)
        .insert_resource(or_exit(humanoid()))
        .insert_resource(Speed(number("--speed", 0.8)))
        .insert_resource(Course {
            seed,
            level: number("--level", 0.5),
            stations: arg("--station").map(|s| s.split(',').map(String::from).collect()),
        });

    if let Some(seconds) = headless_s {
        app.add_systems(FixedPreUpdate, drive);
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

    app.add_plugins((DefaultPlugins, SimPlugin { seed }, ViewerPlugin))
        .add_plugins(CameraPlugin {
            preview: Some((960, 540)),
        })
        .add_systems(Startup, (spawn_eyes, spawn_caption, restart).chain())
        .add_systems(FixedPreUpdate, drive)
        .add_systems(Update, (choose, tell, new_course, look))
        .run();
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
    let mut circuit = world.get_mut::<Circuit>(robot).unwrap();
    circuit.set_filming(true);
    // What the robot gets. The window shows a larger one of the same moment.
    circuit.set_picture_format(PictureFormat {
        width: 64,
        height: 36,
        rate_hz: 30.0,
        samples: 4,
    });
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
            height: Val::Percent(100.0),
            display: Display::None,
            ..default()
        },
    ));
}

/// C: through the robot's eyes, or from outside.
fn look(
    keys: Res<ButtonInput<KeyCode>>,
    preview: Res<Preview>,
    mut images: ResMut<Assets<Image>>,
    mut eyes: Query<(&mut ImageNode, &mut Node), With<Eyes>>,
) {
    let Ok((mut image, mut node)) = eyes.single_mut() else {
        return;
    };
    if keys.just_pressed(KeyCode::KeyC) {
        node.display = match node.display {
            Display::None => Display::Flex,
            _ => Display::None,
        };
    }
    if node.display == Display::None || !(preview.is_changed() || node.is_changed()) {
        return;
    }
    if let Some(picture) = &preview.0 {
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
    }
}

/// N: the next course. R: this one again.
fn new_course(world: &mut World) {
    let keys = world.resource::<ButtonInput<KeyCode>>();
    let (next, again) = (
        keys.just_pressed(KeyCode::KeyN),
        keys.just_pressed(KeyCode::KeyR),
    );
    if next {
        world.resource_mut::<Course>().seed += 1;
    }
    if next || again {
        restart(world);
    }
}

/// A number key switches to that network. A file is read again each time.
fn choose(keys: Res<ButtonInput<KeyCode>>, mut networks: ResMut<Networks>, brains: Query<&Brain>) {
    let Some(i) = DIGITS.iter().position(|key| keys.just_pressed(*key)) else {
        return;
    };
    let Some((name, legs)) = networks.all.get(i) else {
        return;
    };
    for brain in &brains {
        match brain.choose(legs) {
            Ok(()) => info!("switched to {name}"),
            Err(error) => {
                error!("{error}");
                return;
            }
        }
    }
    networks.now = i;
}

/// WASD or the arrows, and Q and E sideways. Without them it follows the lane.
fn drive(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    networks: Res<Networks>,
    speed: Res<Speed>,
    lane: Option<Res<Lane>>,
    mut robots: Query<(&Transform, &mut Circuit), With<Brain>>,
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
    for (at, mut circuit) in &mut robots {
        let speeds = if by_hand == [0.0; 3] {
            follow(&lane.0, at, speed.0)
        } else {
            by_hand
        };
        circuit.send_command(Brain::command(networks.legs(), speeds));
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
        "{}\n{:?}, course {} at {}\nWASD, Q, E: steer   C: its camera   V: panels   R: again   N: next course",
        list.join("\n"),
        brain.mode(),
        course.seed,
        course.level,
    );
    caption.set_if_neq(Text(text));
}
