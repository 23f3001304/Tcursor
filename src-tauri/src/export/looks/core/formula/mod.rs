mod eval;
pub mod fun;
mod more;
mod read;
mod wgsl;

use fun::Fun;
pub use fun::{FUNS, PICTURE};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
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
        read::read(text, names, false)
    }

    // One that may also ask what a picture shows. Only a shader can work it out.
    pub fn seeing(text: &str, names: &[&str]) -> Result<Formula, String> {
        read::read(text, names, true)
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

type Names = &'static [&'static str];
type Known = HashMap<(String, Names), Option<Arc<Formula>>>;
const KEPT: usize = 400;

// The same, read once and then remembered. Nothing when it is empty or makes no sense.
pub fn known(text: &str, names: Names) -> Option<Arc<Formula>> {
    static KNOWN: Mutex<Option<Known>> = Mutex::new(None);
    if text.trim().is_empty() {
        return None;
    }
    let mut lock = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let all = lock.get_or_insert_with(HashMap::new);
    if all.len() > KEPT {
        all.clear();
    }
    let made = || Formula::read(text, names).ok().map(Arc::new);
    all.entry((text.to_string(), names))
        .or_insert_with(made)
        .clone()
}

#[cfg(test)]
#[path = "formula_tests.rs"]
mod tests;

#[cfg(test)]
mod gpu_tests;
