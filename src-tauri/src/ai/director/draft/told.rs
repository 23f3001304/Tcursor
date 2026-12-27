use super::plan::{id_of, removes, Act};
use crate::edit::ops::api::EditOp;
use std::collections::{HashMap, HashSet};

// Which act of a plan made the block that an id stands for.
// INVARIANT: the id of a block that is gone is given to the next one. So an id alone never says which
// block is meant: only an id at one place in the plan does.
pub struct Told {
    // The act that made the block each act is about. Nothing for the blocks of the user.
    pub about: Vec<Option<usize>>,
    // The same for the ids as they are at the end.
    pub owner: HashMap<String, usize>,
    gone: HashSet<(usize, String)>,
}

// A clip that goes takes its video away, and the split that made it still counts. Only when the clip
// before it takes its place is the split undone.
fn as_before(acts: &[&Act], n: usize) -> bool {
    let next = acts.get(n + 1).map(|a| &a.op);
    let grows = |op: &EditOp| {
        matches!(
            op,
            EditOp::UpdateClip {
                src_out_ms: Some(_),
                ..
            }
        )
    };
    !matches!(acts[n].op, EditOp::RemoveClip { .. }) || next.is_some_and(grows)
}

impl Told {
    pub fn of(acts: &[&Act]) -> Told {
        let (mut owner, mut gone) = (HashMap::new(), HashSet::new());
        let mut about = Vec::with_capacity(acts.len());
        for (n, a) in acts.iter().enumerate() {
            let id = id_of(&a.op);
            let from = id.as_ref().and_then(|id| owner.get(id).copied());
            about.push(from);
            if let Some(id) = id.filter(|_| removes(&a.op)) {
                owner.remove(&id);
                let from = from.filter(|_| as_before(acts, n));
                gone.extend(from.map(|from| (from, id)));
            }
            owner.extend(a.made.iter().map(|m| (m.clone(), n)));
        }
        Told { about, owner, gone }
    }

    // The acts of which nothing is left: all they made was taken away again, and nothing else came of it.
    pub fn undone(&self, acts: &[&Act]) -> HashSet<usize> {
        let mut out = HashSet::new();
        for (n, a) in acts.iter().enumerate().rev() {
            let left = a.made.iter().any(|m| !self.gone.contains(&(n, m.clone())));
            let used = (n + 1..acts.len())
                .any(|k| self.about[k] == Some(n) && !acts[k].made.is_empty() && !out.contains(&k));
            if !a.made.is_empty() && !left && !used {
                out.insert(n);
            }
        }
        out
    }
}
