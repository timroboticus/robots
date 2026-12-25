//! One try of the exam as pictures to look at: a few moments, most of them where its story tells of something,
//! each drawn from the side, from above or close to the thing that is carried. Drawn on the processor, without a
//! window or a graphics card.

use std::path::Path;

use bevy::prelude::*;
use engine::prelude::*;
use image::RgbImage;

use super::exam::{Film, Moment, Record, Try, filmed};
use super::picture::{Drawing, Look, sheet};
use crate::tasks::Told;

/// Steps between two moments that a clip can show: 30 a second.
const EVERY: usize = 2;
/// Of these, each how many is a picture of the film: 10 a second.
const FILM_EACH: usize = 3;
/// How long before and after what `around` names (s).
const AROUND_S: (f32, f32) = (2.0, 3.0);
/// After what the story tells, these moments are drawn first, in this order (s).
const BESIDE_S: [f32; 4] = [0.0, 0.3, -0.3, 1.0];

/// Points for a metre close to the hand: a centimetre is 8.
const HAND_PX_PER_M: f32 = 800.0;

pub struct Clip {
    /// `side`, `hand` or `top`.
    pub views: Vec<String>,
    /// From when to when (s): the whole try if neither is given.
    pub from_s: Option<f32>,
    pub to_s: Option<f32>,
    /// Or around the first line of the story that has this in it.
    pub around: Option<String>,
    pub frames: usize,
    /// Also small pictures of the whole span, for a film.
    pub film: bool,
}

/// The moments to draw, `count` of them from `span.0` to `span.1`: first where the story tells of something
/// (`told`, the times), then shortly after and before each, and a quarter of them where the gaps are widest.
pub fn moments(told: &[f32], span: (f32, f32), count: usize) -> Vec<f32> {
    let (from, to) = span;
    let apart = 0.1_f32.min((to - from) / (2.0 * count as f32));
    let told: Vec<f32> = told
        .iter()
        .copied()
        .filter(|t| (from..=to).contains(t))
        .collect();
    // Of more lines than pictures, some from the whole span.
    let few = (count - count / 4).min(told.len());
    let told: Vec<f32> = (0..few).map(|i| told[i * told.len() / few]).collect();
    let mut chosen: Vec<f32> = Vec::new();
    for beside in BESIDE_S {
        for at in told.iter().map(|at| at + beside) {
            let free = chosen.iter().all(|c| (c - at).abs() >= apart);
            if free && (from..=to).contains(&at) && chosen.len() < count - count / 4 {
                chosen.push(at);
            }
        }
    }
    for end in [to, from] {
        if chosen.len() < count && chosen.iter().all(|c| (c - end).abs() >= apart) {
            chosen.push(end);
        }
    }
    chosen.sort_by(f32::total_cmp);
    while chosen.len() < count && to - from > apart * chosen.len() as f32 {
        let widest = chosen
            .windows(2)
            .max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])));
        let Some(gap) = widest.filter(|gap| gap[1] - gap[0] >= 2.0 * apart) else {
            break;
        };
        chosen.push((gap[0] + gap[1]) / 2.0);
        chosen.sort_by(f32::total_cmp);
    }
    chosen
}

/// A moment from one view. `side` and `top` show the whole robot; `hand` shows the thing that it is to carry and
/// 25 cm around it twice, from the side and from above, true to scale, with what stands before it cut away.
fn draw(drawing: &Drawing, moment: &Moment, view: &str, zoom: f32) -> Result<RgbImage, String> {
    let shapes = drawing.inside(&moment.shapes);
    let trunk = drawing.back.transform_point(moment.trunk).with_y(0.6);
    let focus = drawing.back.transform_point(moment.focus);
    let far = f32::MAX;
    Ok(match view {
        "side" => drawing.window(
            Look::Slant,
            trunk,
            Vec2::new(1.7, 1.4),
            235.0 * zoom,
            far,
            &shapes,
        ),
        "top" => drawing.window(
            Look::Above,
            trunk,
            Vec2::new(1.7, 1.4),
            235.0 * zoom,
            far,
            &shapes,
        ),
        "hand" => {
            let size = Vec2::new(0.5, 0.3);
            let level =
                drawing.window(Look::Level, focus, size, HAND_PX_PER_M * zoom, 0.2, &shapes);
            let above =
                drawing.window(Look::Above, focus, size, HAND_PX_PER_M * zoom, 0.3, &shapes);
            sheet(&[level, above], 1)
        }
        other => return Err(format!("--view {other}: side, hand or top")),
    })
}

/// One try again, as the exam counts it, into `folder`: of each view a picture of each chosen moment, and
/// `clip.json` with the try's record, which has its story, and when each picture is of. With `film`, also
/// `film-00000.png` and so on: the span from the side, small, 10 a second.
pub fn clip(
    of: &Try,
    networks: &Path,
    mps: f32,
    told: Told,
    folder: &Path,
    how: &Clip,
) -> Result<Record, String> {
    let (record, film, drawing) = filmed(of, networks, mps, told, EVERY)?;
    let Film {
        moments: film,
        story,
        ..
    } = film;
    let end = film.last().map_or(0.0, |moment| moment.time_s);
    let mut span = (
        how.from_s.unwrap_or(0.0).min(end),
        how.to_s.unwrap_or(end).min(end),
    );
    if let Some(word) = &how.around {
        let Some((at, _)) = story.iter().find(|(_, what)| what.contains(word)) else {
            let story: Vec<String> = story
                .iter()
                .map(|(at, what)| format!("{at:.2} {what}"))
                .collect();
            return Err(format!(
                "no line of the story has `{word}`:\n{}",
                story.join("\n")
            ));
        };
        span = ((at - AROUND_S.0).max(0.0), (at + AROUND_S.1).min(end));
    }
    let wrong = |e: String| format!("{}: {e}", folder.display());
    std::fs::create_dir_all(folder).map_err(|e| wrong(e.to_string()))?;
    let told: Vec<f32> = story.iter().map(|(at, _)| *at).collect();
    let step_s = EVERY as f32 / TIMESTEP_HZ as f32;
    let at = |time_s: f32| ((time_s / step_s).round() as usize).min(film.len().saturating_sub(1));
    let mut chosen: Vec<usize> = moments(&told, span, how.frames)
        .into_iter()
        .map(at)
        .collect();
    chosen.dedup();
    let mut frames = Vec::new();
    for view in &how.views {
        for (i, moment) in chosen.iter().map(|i| &film[*i]).enumerate() {
            let file = format!("{view}-{i:02}.png");
            let picture = draw(&drawing, moment, view, 1.0)?;
            picture
                .save(folder.join(&file))
                .map_err(|e| wrong(e.to_string()))?;
            let time_s = moment.time_s;
            // 5 cm, where the picture is true to scale.
            let bar = if view == "hand" {
                0.05 * HAND_PX_PER_M
            } else {
                0.0
            };
            frames.push(format!(
                r#"{{"view":"{view}","file":"{file}","time":{time_s:.3},"bar_px":{bar}}}"#
            ));
        }
    }
    let mut filmed = 0;
    if how.film {
        let within = (at(span.0)..=at(span.1)).step_by(FILM_EACH);
        for moment in within.filter_map(|i| film.get(i)) {
            let file = folder.join(format!("film-{filmed:05}.png"));
            let picture = draw(&drawing, moment, "side", 0.5)?;
            picture.save(file).map_err(|e| wrong(e.to_string()))?;
            filmed += 1;
        }
    }
    let about = format!(
        r#"{{"record":{},"from":{:.3},"to":{:.3},"frames":[{}],"film":{filmed},"film_hz":{}}}"#,
        record.json(),
        span.0,
        span.1,
        frames.join(","),
        TIMESTEP_HZ as usize / EVERY / FILM_EACH,
    );
    std::fs::write(folder.join("clip.json"), about).map_err(|e| wrong(e.to_string()))?;
    Ok(record)
}
