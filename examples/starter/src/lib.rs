//! Your robot: its parts, its design and its firmware.

use std::path::Path;

use engine::prelude::*;
use framework::prelude::*;

/// Our parts catalog combined with yours from `my_parts/`.
pub fn catalog() -> PartCatalog {
    let mut catalog = parts::catalog();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("my_parts");
    if let Err(e) = catalog.load_dir(&dir) {
        panic!("{}: {e}", dir.display());
    }
    catalog
}

/// Reads a robot: a file in `robots/`, or a path to one.
pub fn design(file: &str) -> RobotDesign {
    let ours = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("robots")
        .join(file);
    let path = if ours.exists() { ours } else { file.into() };
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    RobotDesign::from_ron(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Example firmware: drive forward, and turn right on the spot for a moment whenever the lidar
/// sees something closer than `stop_m`. It sees only what is wired to the MCU, at the sensor's
/// own rate and noise.
pub struct Explorer {
    pub pins: DrivePins,
    pub lidar: String,
    pub stop_m: f32,
    turn_until_s: f32,
}

impl Explorer {
    pub fn new(pins: DrivePins, lidar: &str, stop_m: f32) -> Self {
        Self {
            pins,
            lidar: lidar.into(),
            stop_m,
            turn_until_s: 0.0,
        }
    }
}

impl Controller for Explorer {
    fn reset(&mut self) {
        self.pins.reset();
        self.turn_until_s = 0.0;
    }

    fn tick(&mut self, io: &mut McuIo) {
        if io.range_m(&self.lidar).is_some_and(|d| d < self.stop_m) {
            self.turn_until_s = io.time_s + 0.3;
        }
        if io.time_s < self.turn_until_s {
            self.pins.drive(io, 0.6, -0.6);
        } else {
            self.pins.drive(io, 0.8, 0.8);
        }
    }
}
