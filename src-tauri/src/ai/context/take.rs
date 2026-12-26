use crate::actions::model::{ActionEvent, ActionKind, ActionLog};
use crate::ai::error::AiError;
use crate::ai::plan::schema::ClickAt;
use crate::edit::model::EditDoc;
use crate::events::model::{EventKind, EventLog};
use crate::events::track::cursortype::CursorTrack;
use crate::events::track::typing::TypingLog;
use crate::export::coordmap::to_frame;
use crate::export::pipeline::{silence, timeline};
use crate::export::render::RenderMeta;
use crate::session::paths::ProjectPaths;

pub struct Take {
    pub doc: EditDoc,
    pub log: EventLog,
    pub actions: Vec<ActionEvent>,
    pub cursor: CursorTrack,
    pub typing: Vec<u32>,
    pub silence: Option<Vec<(u32, u32)>>,
    pub dur_ms: u32,
    pub shift: i64,
}

pub(crate) fn sh(t: u32, shift: i64) -> u32 {
    (t as i64 + shift).max(0) as u32
}

impl Take {
    pub fn load(paths: &ProjectPaths) -> Result<Take, AiError> {
        let doc = crate::edit::seed::load_or_seed(paths);
        let dur_ms = match crate::edit::seed::true_duration_ms(paths) {
            0 => doc.trim.out_ms,
            t => t,
        };
        let log = EventLog::load(&paths.events()).map_err(|_| AiError::recording())?;
        let actions = ActionLog::load(&paths.actions())
            .map(|a| a.actions)
            .unwrap_or_default();
        Ok(Take {
            silence: silence_of(paths, &log),
            cursor: CursorTrack::load(&paths.cursor()),
            typing: TypingLog::load(&paths.typing()).ms,
            shift: crate::edit::seed::output_shift(paths),
            doc,
            log,
            actions,
            dur_ms,
        })
    }

    pub fn clicks(&self) -> Vec<ClickAt> {
        let screen = &self.log.screen;
        let (w, h) = (screen.w.max(1) as f32, screen.h.max(1) as f32);
        self.log
            .events
            .iter()
            .filter(|e| e.kind == EventKind::Down)
            .map(|e| {
                let p = to_frame(screen, e.x, e.y);
                ClickAt {
                    t_ms: sh(e.t, self.shift),
                    x: (p.x as f32 / w).clamp(0.0, 1.0),
                    y: (p.y as f32 / h).clamp(0.0, 1.0),
                }
            })
            .collect()
    }

    pub fn layout_times(&self) -> Vec<u32> {
        self.actions
            .iter()
            .filter(|a| matches!(a.kind, ActionKind::SetLayout(_)))
            .map(|a| sh(a.t, self.shift))
            .collect()
    }
}

// INVARIANT: a recorded track that cannot be measured counts as never silent. Calling it silent
// would offer to cut out speech.
fn silence_of(paths: &ProjectPaths, log: &EventLog) -> Option<Vec<(u32, u32)>> {
    if !paths.mic().exists() && !paths.system().exists() {
        return None;
    }
    let tl = timeline::build_timeline(paths, log, 60);
    let video_start = tl.frames.first().copied().unwrap_or(0);
    let video_end = tl.frames.last().copied().unwrap_or(video_start);
    let meta = RenderMeta {
        video_start,
        video_end: video_end.max(video_start + 1),
        tl,
        out_w: 0,
        out_h: 0,
        sw: 0,
        sh: 0,
        screen_bytes: 0,
        audio_offset_ms: 0,
        screen_crop: None,
        webcam_w: 0,
        webcam_h: 0,
        trim: Default::default(),
        mic_volume: 1.0,
        sys_volume: 1.0,
    };
    Some(silence::detect(paths, &meta).unwrap_or_default())
}

#[cfg(test)]
#[path = "take_tests.rs"]
pub(crate) mod tests;
