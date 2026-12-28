use crate::ai::context::take::tests::{ev, take};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::eyes::{Eyes, Frame};
use crate::ai::screen::Area;
use crate::edit::captions::{Caption, CaptionWord};
use crate::edit::model::EditDoc;
use crate::edit::object::{Kind as ObjectKind, Object};
use crate::events::model::EventKind;
use crate::objects::find::Glimpse;
use std::sync::{Arc, Mutex};

pub type Seen = Arc<Mutex<Vec<(bool, u32)>>>;

// Eyes that see one flat colour and remember what they were asked for.
pub struct FlatEyes(pub Seen);

impl Eyes for FlatEyes {
    fn recording(&mut self, at_ms: u32) -> Result<Frame, String> {
        self.0.lock().unwrap().push((false, at_ms));
        Ok(Frame::flat(320, 180, [40, 80, 160]))
    }

    // A box has round corners, and around a point there is a disc. On the right there is a card, which one point finds.
    fn object(&mut self, o: &Object, corners: bool) -> Result<Glimpse, String> {
        let mut object = o.clone();
        if corners && o.kind == ObjectKind::Box {
            object.round = 12.0;
        }
        if corners && o.points.len() == 1 && o.points[0][0] > 0.8 {
            let rect = Some([0.8, 0.1, 0.15, 0.3]);
            (object.kind, object.rect, object.points) = (ObjectKind::Box, rect, Vec::new());
        }
        let at = |i: usize| ((i % 320) as f32 / 320.0, (i / 320) as f32 / 180.0);
        let (rect, point) = (object.rect, object.points.first().copied());
        let on = |i: usize| match (rect, point) {
            (_, Some(p)) => (at(i).0 - p[0]).hypot(at(i).1 - p[1]) < 0.1,
            (Some(r), None) => Area::of(r).has(at(i).0, at(i).1),
            _ => true,
        };
        Ok(Glimpse {
            object,
            size: (320, 180),
            rgb: vec![120; 320 * 180 * 3],
            shape: (0..320 * 180).map(|i| on(i) as u8 * 255).collect(),
        })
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
