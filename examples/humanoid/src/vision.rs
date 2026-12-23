//! A detector on the pictures of the robot's camera, and a view of exactly what it got with what it found.

use std::path::Path;
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use engine::prelude::*;
use ort::session::Session;
use ort::value::Tensor;

const MIN_SCORE: f32 = 0.35;
const MAX_OVERLAP: f32 = 0.7;
/// What a letterboxed YOLO model has around its picture.
const GREY: f32 = 114.0 / 255.0;

pub struct Found {
    pub name: String,
    pub score: f32,
    /// Left, top, right and bottom as shares of the picture.
    pub at: [f32; 4],
}

/// A YOLO model from an ONNX file that Ultralytics made, YOLO8 to YOLO26.
pub struct Detector {
    session: Session,
    names: Vec<String>,
    width: usize,
    height: usize,
}

impl Detector {
    pub fn load(file: &Path) -> Result<Self, String> {
        let wrong = |e: String| format!("{}: {e}", file.display());
        let environment = ort::init().with_telemetry(false).build();
        let environment = environment.map_err(|e| wrong(e.to_string()))?;
        let mut builder = Session::builder(&environment).map_err(|e| wrong(e.to_string()))?;
        builder = builder
            .with_intra_threads(4)
            .map_err(|e| wrong(e.to_string()))?;
        let session = builder
            .commit_from_file(file)
            .map_err(|e| wrong(e.to_string()))?;
        let names = session.metadata().ok().and_then(|m| m.custom("names"));
        // As in {0: 'person', 1: 'bicycle'}.
        let names = names.ok_or_else(|| wrong("it has no class names".into()))?;
        let names = names.split('\'').skip(1).step_by(2).map(String::from);
        let names = names.collect();
        let shape = session.inputs()[0].dtype().tensor_shape();
        let shape: Vec<i64> = shape.map(|s| s.to_vec()).unwrap_or_default();
        let [_, 3, height @ 1..=4096, width @ 1..=4096] = shape[..] else {
            return Err(wrong(format!("its input is {shape:?}")));
        };
        Ok(Self {
            session,
            names,
            width: width as usize,
            height: height as usize,
        })
    }

    /// The largest 16:9 picture that fits its input.
    pub fn picture_px(&self) -> (u32, u32) {
        (self.width as u32, (self.width * 9 / 16) as u32)
    }

    /// `picture` as large as [`Detector::picture_px`] says.
    pub fn find(&mut self, picture: &Picture) -> Result<Vec<Found>, String> {
        let (w, h) = (picture.width as usize, picture.height as usize);
        if w != self.width || h > self.height {
            return Err(format!("a picture of {w} x {h} doesn't fit"));
        }
        let top = (self.height - h) / 2;
        let plane = self.width * self.height;
        let mut input = vec![GREY; 3 * plane];
        for (i, value) in picture.rgb.iter().enumerate() {
            input[i % 3 * plane + top * w + i / 3] = f32::from(*value) / 255.0;
        }
        let shape = [1, 3, self.height, self.width];
        let input = Tensor::from_array((shape, input)).map_err(|e| e.to_string())?;
        let outputs = self.session.run(ort::inputs![input]);
        let outputs = outputs.map_err(|e| e.to_string())?;
        let (shape, values) = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| e.to_string())?;
        let mut boxes = match shape[..] {
            [1, _, 6] => finished(values),
            [1, rows, count] if rows as usize == 4 + self.names.len() => {
                candidates(values, count as usize)
            }
            _ => return Err(format!("can't read its output of {shape:?}")),
        };
        boxes.retain(|b| b.score >= MIN_SCORE && b.class < self.names.len());
        let share = |x: f32, of: usize| (x / of as f32).clamp(0.0, 1.0);
        let top = top as f32;
        Ok(without_duplicates(boxes)
            .into_iter()
            .map(|b| Found {
                name: self.names[b.class].clone(),
                score: b.score,
                at: [
                    share(b.at[0], w),
                    share(b.at[1] - top, h),
                    share(b.at[2], w),
                    share(b.at[3] - top, h),
                ],
            })
            .collect())
    }
}

struct Candidate {
    /// Left, top, right and bottom in pixels of the input.
    at: [f32; 4],
    score: f32,
    class: usize,
}

fn finished(values: &[f32]) -> Vec<Candidate> {
    let rows = values.as_chunks::<6>().0.iter();
    rows.map(|&[x0, y0, x1, y1, score, class]| Candidate {
        at: [x0, y0, x1, y1],
        score,
        class: class as usize,
    })
    .collect()
}

/// One column each: middle, size and a score for every class.
fn candidates(values: &[f32], count: usize) -> Vec<Candidate> {
    let rows: Vec<&[f32]> = values.chunks_exact(count).collect();
    (0..count)
        .map(|i| {
            let [x, y, w, h] = [0, 1, 2, 3].map(|row| rows[row][i]);
            let scores = rows[4..].iter().map(|row| row[i]).enumerate();
            let best = scores.max_by(|a, b| a.1.total_cmp(&b.1));
            let (class, score) = best.expect("there are classes");
            Candidate {
                at: [x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0],
                score,
                class,
            }
        })
        .collect()
}

/// The best of those of one class that overlap.
fn without_duplicates(mut boxes: Vec<Candidate>) -> Vec<Candidate> {
    let area = |[x0, y0, x1, y1]: [f32; 4]| (x1 - x0).max(0.0) * (y1 - y0).max(0.0);
    boxes.sort_by(|a, b| b.score.total_cmp(&a.score));
    let mut kept: Vec<Candidate> = Vec::new();
    for new in boxes {
        let same = |old: &Candidate| {
            let (a, b) = (old.at, new.at);
            let both = area([
                a[0].max(b[0]),
                a[1].max(b[1]),
                a[2].min(b[2]),
                a[3].min(b[3]),
            ]);
            old.class == new.class && both > MAX_OVERLAP * (area(a) + area(b) - both)
        };
        if !kept.iter().any(same) {
            kept.push(new);
        }
    }
    kept
}

/// The newest picture that the detector finished, and what it found there.
#[derive(Resource, Default)]
pub struct Sight(pub Option<(Arc<Picture>, Vec<Found>)>);

#[derive(Resource)]
struct Work {
    pictures: SyncSender<Arc<Picture>>,
    done: Mutex<Receiver<(Arc<Picture>, Vec<Found>)>>,
    last: Option<Arc<Picture>>,
}

/// Runs the detector beside the simulation, on the newest picture that the followed robot's computer has.
pub struct VisionPlugin(pub Mutex<Option<Detector>>);

impl Plugin for VisionPlugin {
    fn build(&self, app: &mut App) {
        let mut detector = self.0.lock().unwrap().take().expect("built once");
        let (pictures, waiting) = sync_channel::<Arc<Picture>>(1);
        let (finished, done) = sync_channel(4);
        std::thread::spawn(move || {
            for picture in waiting {
                match detector.find(&picture) {
                    Ok(found) => {
                        if finished.send((picture, found)).is_err() {
                            return;
                        }
                    }
                    Err(error) => error!("the detector: {error}"),
                }
            }
        });
        app.init_resource::<Sight>()
            .insert_resource(Work {
                pictures,
                done: Mutex::new(done),
                last: None,
            })
            .add_systems(Update, detect);
    }
}

fn detect(
    robots: Query<&Circuit, With<CameraTarget>>,
    mut work: ResMut<Work>,
    mut sight: ResMut<Sight>,
) {
    if let Some(newest) = work.done.lock().unwrap().try_iter().last() {
        sight.0 = Some(newest);
    }
    let camera = robots.single().ok();
    let camera = camera.and_then(|c| c.state.cameras.values().next());
    let Some(picture) = camera.and_then(|c| c.picture.clone()) else {
        return;
    };
    let old = |last: &Arc<Picture>| Arc::ptr_eq(last, &picture);
    // While it is busy it misses pictures.
    if !work.last.as_ref().is_some_and(old) && work.pictures.try_send(picture.clone()).is_ok() {
        work.last = Some(picture);
    }
}
