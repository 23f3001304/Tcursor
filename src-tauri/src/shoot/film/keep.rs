use super::roll::FPS;
use crate::events::model::{Button, EventKind, MouseEvent, ScreenInfo};
use crate::events::track::cursorlayer::CursorLayerBuilder;
use crate::events::track::cursortype::CursorType;
use crate::process::replace::replace;
use crate::session::paths::ProjectPaths;
use crate::session::record::keep::files::{save_sync, Inputs};
use crate::session::sync::SyncLog;
use crate::settings::cursor::CursorStyle;
use crate::shoot::run::stage::Touch;
use serde::{Deserialize, Serialize};

pub const STEPS_FILE: &str = "shoot.json";

// One step in the finished recording.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Mark {
    pub start_ms: u32,
    pub end_ms: u32,
    // What was done, as a line for people.
    pub did: String,
    // Where it was: left, top, width and height in parts of the picture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<[f32; 4]>,
    // The moment of a click.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub click_ms: Option<u32>,
}

// What the hand did while the film ran.
#[derive(Clone, Debug, Default)]
pub struct Taken {
    pub events: Vec<MouseEvent>,
    pub typing: Vec<u32>,
    pub cursor: Vec<(u32, CursorType)>,
    pub marks: Vec<Mark>,
}

impl Taken {
    // `at` in pixels of the film.
    pub fn touch(&mut self, t: u32, at: [f32; 2], how: Touch) {
        let kind = match how {
            Touch::Move => EventKind::Move,
            Touch::Down => EventKind::Down,
            Touch::Up => EventKind::Up,
        };
        self.events.push(MouseEvent {
            t,
            kind,
            x: at[0].round() as i32,
            y: at[1].round() as i32,
            button: (how != Touch::Move).then_some(Button::Left),
        });
    }

    pub fn shape(&mut self, t: u32, shape: CursorType) {
        if self.cursor.last().map(|s| s.1) != Some(shape) {
            self.cursor.push((t, shape));
        }
    }
}

// Writes everything but the film, so that the folder is a recording like any other.
pub fn keep(
    paths: &ProjectPaths,
    taken: Taken,
    size: (u32, u32),
    frames: u64,
) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("The recording cannot be saved: {e}");
    let mut settings = crate::settings::store::load();
    // INVARIANT: the pointer is not in the picture, so the editor has to draw it.
    settings.cursor.style = CursorStyle::Enhanced;
    let bytes = serde_json::to_vec(&settings).map_err(|e| e.to_string())?;
    replace(&paths.settings(), |p| std::fs::write(p, &bytes)).map_err(failed)?;
    let steps = serde_json::to_vec(&taken.marks).map_err(|e| e.to_string())?;
    replace(&paths.folder.join(STEPS_FILE), |p| {
        std::fs::write(p, &steps)
    })
    .map_err(failed)?;
    let screen = ScreenInfo {
        w: size.0,
        h: size.1,
        origin_x: 0,
        origin_y: 0,
    };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let inputs = Inputs {
        events: taken.events,
        actions: Vec::new(),
        typing: taken.typing,
        cursor: (taken.cursor, CursorLayerBuilder::default()),
        screen,
        started_unix_ms: now.map_or(0, |d| d.as_millis() as u64),
    };
    inputs.save(paths, 0);
    let sync = SyncLog {
        frames: (0..frames).map(|i| (i * 1000 + FPS / 2) / FPS).collect(),
        ..SyncLog::default()
    };
    save_sync(paths, &sync, screen);
    Ok(())
}
