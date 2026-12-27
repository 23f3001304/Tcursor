use crate::ai::context::take::tests::{ev, take};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::eyes::{Eyes, Frame};
use crate::edit::captions::{Caption, CaptionWord};
use crate::edit::model::EditDoc;
use crate::events::model::EventKind;
use std::sync::{Arc, Mutex};

pub type Seen = Arc<Mutex<Vec<(bool, u32)>>>;

// Eyes that see one flat colour and remember what they were asked for.
pub struct FlatEyes(pub Seen);

impl Eyes for FlatEyes {
    fn recording(&mut self, at_ms: u32) -> Result<Frame, String> {
        self.0.lock().unwrap().push((false, at_ms));
        Ok(Frame::flat(320, 180, [40, 80, 160]))
    }

    fn draft(&mut self, _doc: &EditDoc, out_ms: u32) -> Result<Frame, String> {
        self.0.lock().unwrap().push((true, out_ms));
        Ok(Frame::flat(320, 180, [160, 80, 40]))
    }
}

pub fn caption(id: &str, start_ms: u32, end_ms: u32, text: &str) -> Caption {
    let words: Vec<&str> = text.split(' ').collect();
    let each = (end_ms - start_ms) / words.len() as u32;
    let word = |(i, w): (usize, &&str)| CaptionWord {
        start_ms: start_ms + i as u32 * each,
        end_ms: start_ms + (i as u32 + 1) * each,
        text: w.to_string(),
    };
    Caption {
        id: id.into(),
        start_ms,
        end_ms,
        text: text.into(),
        words: words.iter().enumerate().map(word).collect(),
    }
}

// Thirty seconds of a 1920 x 1080 screen: clicks at 5 s and 12 s, words from 8 s to 10 s.
pub fn workspace() -> (Workspace, Seen) {
    let mut t = take(
        30_000,
        vec![
            ev(0, EventKind::Move, 100, 100),
            ev(5_000, EventKind::Down, 960, 540),
            ev(12_000, EventKind::Down, 1_536, 216),
        ],
    );
    t.doc.captions = vec![caption("cap0", 8_000, 10_000, "this is the new board")];
    let seen = Seen::default();
    let eyes = Box::new(FlatEyes(seen.clone()));
    (Workspace::with(t, false, eyes), seen)
}
