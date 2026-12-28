use super::draft::DraftView;
use super::session::WarmSlot;
use super::{base64_encode, jpeg_encode};
use crate::edit::effect::EffectKind;
use crate::edit::look::{Look, DEFAULT_STRENGTH};
use crate::edit::model::EditDoc;
use crate::export::looks::catalog::{Entry, Need};
use crate::platform::Platform;
use crate::ports::system::SystemPort;
use crate::session::paths::ProjectPaths;
use anyhow::Result;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Arc;

mod card;
pub(crate) use card::{card, Card, Of};

const MAX_WIDTH: u32 = 640;
const BOX: [f32; 4] = [0.34, 0.36, 0.34, 0.26];
const PARTS: [[f32; 4]; 4] = [
    [0.05, 0.10, 0.22, 0.32],
    [0.34, 0.12, 0.28, 0.32],
    [0.68, 0.38, 0.27, 0.36],
    [0.12, 0.58, 0.30, 0.28],
];
const MOMENTS: [f32; 4] = [0.08, 0.36, 0.62, 0.9];

#[derive(Serialize, Debug)]
pub struct LookStill {
    pub look: String,
    pub jpeg: String,
}

// The recording with one look on it, drawn small. It is kept between calls: opening it is the slow part.
pub(crate) struct Cards {
    folder: String,
    edge: u32,
    view: DraftView,
    film_ms: u32,
}

#[derive(Default)]
pub struct CardsSession(WarmSlot<Cards>);

// The user's own picture and background without anything that would cover the look. What hides
// private things stays.
fn bare(doc: &EditDoc) -> EditDoc {
    let mut doc = doc.clone();
    doc.effects
        .retain(|e| matches!(e.kind, EffectKind::Blur | EffectKind::Pixelate));
    doc.zooms.clear();
    doc.looks.clear();
    doc.captions.clear();
    doc.texts.clear();
    doc.camera_moves.clear();
    doc
}

fn sample(e: &Entry, start_ms: u32, film_ms: u32) -> Look {
    let needs = |n: Need| e.needs.contains(&n);
    let stills = MOMENTS.map(|m| (film_ms as f32 * m) as u32);
    Look {
        id: "look0".into(),
        look: e.key.clone(),
        start_ms,
        end_ms: start_ms + (e.secs * 1000.0) as u32,
        whole: false,
        strength: DEFAULT_STRENGTH,
        set: Default::default(),
        rect: needs(Need::Rect).then_some(BOX),
        parts: if needs(Need::Parts) {
            PARTS.to_vec()
        } else {
            Vec::new()
        },
        stills: if needs(Need::Stills) {
            stills.to_vec()
        } else {
            Vec::new()
        },
        words: None,
        made: None,
        art: None,
        stand: Default::default(),
        only: None,
        layer: 0,
        flush: (false, false),
    }
}

impl Cards {
    fn open(folder: &str, edge: u32, doc: &EditDoc, system: &dyn SystemPort) -> Result<Cards> {
        let paths = ProjectPaths {
            folder: PathBuf::from(folder),
        };
        let view = DraftView::open(&paths, doc, edge, system)?.without_camera();
        let film_ms = (view.meta.video_end - view.meta.video_start) as u32;
        Ok(Cards {
            folder: folder.into(),
            edge,
            view,
            film_ms,
        })
    }

    pub(crate) fn draw(&mut self, card: Card, at_ms: u32) -> Result<Vec<u8>> {
        let best = (card.best * 1000.0) as u32;
        let last = self.view.renderer.time_map().out_dur_ms().max(1) - 1;
        let start = at_ms.min(last).saturating_sub(best);
        let click = card.click.then_some(start);
        let look = match card.of {
            Of::Entry(e) => sample(e, start, self.film_ms),
            Of::Own(k) => Look {
                start_ms: start,
                end_ms: start + (card.secs * 1000.0) as u32,
                ..*k
            },
        };
        self.view.moving(card.moves.then_some(start + best));
        self.view.renderer.try_on(look, click);
        let px = self.view.frame((start + best).min(last))?;
        let (w, h) = self.view.size();
        jpeg_encode(&px, w, h)
    }
}

fn draw_all(
    slot: &CardsSession,
    system: &dyn SystemPort,
    (folder, at_ms, looks, width): (&str, u32, &[String], u32),
) -> Result<Vec<LookStill>, String> {
    let edge = width.clamp(64, MAX_WIDTH) & !1;
    let doc = bare(&crate::edit::seed::load_or_seed(&ProjectPaths {
        folder: PathBuf::from(folder),
    }));
    slot.0.with(
        |mut c: Cards| {
            let same = c.folder == folder && c.edge == edge && c.view.fits(&doc);
            same.then(|| {
                c.view.show(&doc);
                c
            })
        },
        || Cards::open(folder, edge, &doc, system).map_err(|e| e.to_string()),
        |c| {
            let one = |key: &String| {
                let jpeg = c.draw(card(key)?, at_ms);
                let jpeg = jpeg.inspect_err(|e| eprintln!("[PREVIEW] card of {key}: {e}"));
                Some(LookStill {
                    look: key.clone(),
                    jpeg: base64_encode(&jpeg.ok()?),
                })
            };
            Ok(looks.iter().filter_map(one).collect())
        },
    )
}

#[tauri::command]
pub async fn look_stills(
    folder: String,
    at_ms: u32,
    looks: Vec<String>,
    width: u32,
    app: tauri::AppHandle,
) -> Result<Vec<LookStill>, String> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || {
        let (slot, platform) = (app.state::<CardsSession>(), app.state::<Arc<Platform>>());
        draw_all(
            &slot,
            platform.system.as_ref(),
            (&folder, at_ms, &looks, width),
        )
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
#[path = "look_stills_tests.rs"]
mod tests;
