//! `cargo run --release -- [--course N] [--level 0-1] [--station NAME] [--network NAME|FILE] [--speed M/S]
//! [--headless SECONDS]`

use std::path::Path;

use bevy::prelude::*;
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
        .add_systems(Startup, (spawn_caption, restart))
        .add_systems(FixedPreUpdate, drive)
        .add_systems(Update, (choose, tell, new_course))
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
        "{}\n{:?}, course {} at {}\nWASD, Q, E: steer   R: again   N: next course",
        list.join("\n"),
        brain.mode(),
        course.seed,
        course.level,
    );
    caption.set_if_neq(Text(text));
}
