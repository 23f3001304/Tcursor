mod eval;
pub mod fun;
mod more;
mod read;
mod table;
mod wgsl;

use fun::Fun;
pub use fun::{DRAWING, FUNS, PICTURE};
use read::Knows;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
pub use table::Table;
pub use wgsl::help;

// A small calculation that a person or a model writes, such as `sin(t * 3 - i * 0.4) * 0.2`. It has only
// numbers, the names it is given, and the functions of `FUNS`: no loops and no memory, so it always ends.
// A name counts on after those that are given: the results of the steps before the last one.
#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Num(f32),
    Name(usize),
    Call(Fun, Vec<Node>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Formula {
    // Steps with a name of their own, as in `n = fbm(x, y); n * n`.
    pub steps: Vec<(String, Node)>,
    pub top: Node,
}

pub const MAX_LONG: usize = 600;
pub const MAX_PARTS: usize = 260;
pub const MAX_DEEP: usize = 40;
pub const MAX_OWN: usize = 12;

impl Formula {
    pub fn read(text: &str, names: &[&str]) -> Result<Formula, String> {
        read::read(text, names, Knows::Sums)
    }

    // One that may also ask what a picture shows. Only a shader can work it out.
    pub fn seeing(text: &str, names: &[&str]) -> Result<Formula, String> {
        read::read(text, names, Knows::Picture)
    }

    // One of a drawing, which may also ask what stands in a table.
    pub fn drawing(text: &str, names: &[&str]) -> Result<Formula, String> {
        read::read(text, names, Knows::Table)
    }

    // Whether the result depends on this name.
    pub fn uses(&self, name: usize) -> bool {
        fn has(n: &Node, name: usize) -> bool {
            match n {
                Node::Num(_) => false,
                Node::Name(i) => *i == name,
                Node::Call(_, all) => all.iter().any(|n| has(n, name)),
            }
        }
        self.steps.iter().any(|s| has(&s.1, name)) || has(&self.top, name)
    }
}

type Read = Option<Arc<Formula>>;
const KEPT: usize = 1200;

// Read once and then remembered. `which` stands for the names it knows. INVARIANT: a drawing asks for thousands of
// them in every frame, so one that is known already is found without a copy of its text.
fn kept(text: &str, which: (usize, u64), read: impl Fn() -> Result<Formula, String>) -> Read {
    type Known = HashMap<(usize, u64), HashMap<String, Read>>;
    static KNOWN: Mutex<Option<Known>> = Mutex::new(None);
    if text.trim().is_empty() {
        return None;
    }
    let mut lock = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let all = lock.get_or_insert_with(HashMap::new).entry(which);
    let all = all.or_default();
    if let Some(f) = all.get(text) {
        return f.clone();
    }
    if all.len() > KEPT {
        all.clear();
    }
    let f = read().ok().map(Arc::new);
    all.insert(text.to_string(), f.clone());
    f
}

// The same, read once and then remembered. Nothing when it is empty or makes no sense.
pub fn known(text: &str, names: &'static [&'static str]) -> Read {
    kept(text, (names.as_ptr() as usize, names.len() as u64), || {
        Formula::read(text, names)
    })
}

// One of a drawing. `which` is a number that stands for these names, for the drawing has some of its own.
pub fn drawn(text: &str, which: u64, names: impl Fn() -> Vec<String>) -> Read {
    kept(text, (0, which), || {
        let all = names();
        let all: Vec<&str> = all.iter().map(String::as_str).collect();
        Formula::drawing(text, &all)
    })
}

#[cfg(test)]
#[path = "formula_tests.rs"]
mod tests;

#[cfg(test)]
mod gpu_tests;

#[cfg(test)]
#[path = "table_tests.rs"]
mod table_tests;
