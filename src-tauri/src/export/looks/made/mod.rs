pub mod code;
pub mod letters;
pub mod time;
mod values;

use crate::edit::made::check::read_frame;
use crate::edit::made::parts::{Of, Part};
use crate::edit::made::Made;
use crate::export::looks::core::formula::Formula;
use crate::export::looks::ink::pen::own::Own;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
pub use values::{in_middle, numbers, Eye};

// The shader sections that written effects are put into, one for pixels and one for sheets.
pub const MADE: &str = "made";
pub const GLASS: &str = "made glass";
const KEPT: usize = 64;

// One part of a written effect, ready to be drawn.
pub struct Drawn {
    pub own: Arc<Own>,
    // How many corners a sheet has and how many sheets there are. Pixels have none.
    pub sheets: Option<[u32; 2]>,
    pub of: Of,
    // It shows the words of the text it is on.
    pub words: bool,
    // It only asks where they are.
    pub asks: bool,
    // Sheets that lie over each other in their order, so that one is seen through another.
    pub glass: bool,
    // What has to be worked out once for a frame, in the order of `Sheets::frame`.
    frame: Vec<Option<Formula>>,
}

pub type AllDrawn = Arc<Vec<Drawn>>;

// The code of an effect depends on its formulas alone, not on where its sliders stand.
// INVARIANT: this holds everything `code` looks at.
fn key(m: &Made) -> String {
    let word = m.word.is_some();
    format!("{:?}|{:?}|{word}|{:?}", m.on, m.knob_keys(), m.parts)
}

// The parts of an effect, made once and then remembered. Nothing when a formula makes no sense.
pub fn drawn(m: &Made) -> AllDrawn {
    static KNOWN: Mutex<Option<HashMap<String, AllDrawn>>> = Mutex::new(None);
    let key = key(m);
    let mut lock = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let all = lock.get_or_insert_with(HashMap::new);
    if let Some(known) = all.get(&key) {
        return known.clone();
    }
    if all.len() >= KEPT {
        all.clear();
    }
    let parts: Option<Vec<Drawn>> = (0..m.parts.len()).map(|i| one(m, i)).collect();
    let made = Arc::new(parts.unwrap_or_default());
    all.insert(key, made.clone());
    made
}

// Whether the window or a still is on the sheets that this code draws.
pub fn reads_window(own: &Own) -> bool {
    let code = own.fx.as_deref().unwrap_or_default();
    ["const OF = 0;", "const OF = 3;"]
        .iter()
        .any(|of| code.contains(of))
}

// Whether pixels show moments of the recording.
pub fn reads_stills(own: &Own) -> bool {
    let code = own.fx.as_deref().unwrap_or_default();
    code.contains("const STILL = true;")
}

fn one(m: &Made, nth: usize) -> Option<Drawn> {
    let code = code::code(m, nth).ok()?;
    let (sheets, of, words, glass) = match &m.parts[nth] {
        Part::Pixels(p) => (None, Of::Picture, p.words, false),
        Part::Sheets(s) => {
            let of = code::shown(m, s);
            let words = of == Of::Words;
            (Some([s.corners(), s.many]), of, words, s.glass || words)
        }
    };
    Some(Drawn {
        own: Arc::new(Own {
            key: code.clone(),
            ink: None,
            fx: Some(code),
        }),
        sheets,
        of,
        words,
        asks: m.parts[nth].asks_for_words(),
        glass,
        frame: read_frame(m, nth),
    })
}

#[cfg(test)]
#[path = "made_tests.rs"]
pub(crate) mod tests;
