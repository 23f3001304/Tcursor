use crate::ai::context::items::{ItemKind, Items};
use crate::ai::llm::node::{object, one_of, typed, Node};
use crate::ai::plan::field::Field;
use crate::ai::plan::schema::ProposalKind;
use crate::ai::plan::shape::{changeable, Shape, SHAPES};

pub const EVERYTHING: &str = "everything";
pub const ALL: &str = "_all";

const ALTERED: [ItemKind; 10] = [
    ItemKind::Zoom,
    ItemKind::Layout,
    ItemKind::Spotlight,
    ItemKind::Mask,
    ItemKind::Highlight,
    ItemKind::Text,
    ItemKind::Caption,
    ItemKind::Cut,
    ItemKind::Speed,
    ItemKind::Trim,
];

#[derive(Clone, Copy)]
enum Whom<'a> {
    New,
    One(&'a [&'a str]),
    All(&'a [&'a str]),
}

pub struct Offer<'a> {
    pub asked: bool,
    pub items: &'a Items,
}

fn alike(kind: ItemKind) -> Vec<Field> {
    let own = |f: &&Field| !matches!(f, Field::From | Field::To | Field::Rect | Field::Words);
    changeable(kind).iter().filter(own).copied().collect()
}

impl Offer<'_> {
    pub fn shapes(&self) -> impl Iterator<Item = &'static Shape> {
        let asked = self.asked;
        SHAPES
            .iter()
            .filter(move |s| asked || !s.kind.needs_asking())
    }

    fn handles(&self) -> Vec<(ItemKind, Vec<&str>)> {
        if !self.asked {
            return Vec::new();
        }
        ALTERED
            .into_iter()
            .map(|k| {
                let names = self.items.of_kind(k).map(|i| i.handle.as_str()).collect();
                (k, names)
            })
            .filter(|(_, names): &(_, Vec<&str>)| !names.is_empty())
            .collect()
    }

    fn sorts(&self) -> Vec<&'static str> {
        let mut out: Vec<&str> = self.handles().iter().map(|(k, _)| k.name()).collect();
        if !out.is_empty() {
            out.push(EVERYTHING);
        }
        out
    }

    // INVARIANT: `plan` is the first thing the model writes. It works out what the request is about
    // before it commits to an id or a time. Asked for the reason afterwards it picks wrong and then
    // explains why it was wrong.
    pub fn schema(&self) -> Node {
        let mut any: Vec<Node> = Vec::new();
        for (kind, names) in self.handles() {
            any.extend(changes(Whom::One(&names), changeable(kind)));
            any.extend(changes(Whom::All(&[kind.name()]), &alike(kind)));
        }
        let ids: Vec<&str> = self.handles().into_iter().flat_map(|(_, n)| n).collect();
        if !ids.is_empty() {
            any.push(edit(ProposalKind::Remove, Whom::One(&ids), &[], &[]));
            any.push(edit(
                ProposalKind::Remove,
                Whom::All(&self.sorts()),
                &[],
                &[],
            ));
        }
        any.extend(
            self.shapes()
                .map(|s| edit(s.kind, Whom::New, s.needs, s.may)),
        );
        let edits = Node::Obj(vec![
            ("type", "array".into()),
            ("items", Node::Obj(vec![("anyOf", Node::List(any))])),
        ]);
        let line = typed("string");
        object(
            vec![("plan", line.clone()), ("edits", edits), ("note", line)],
            vec![],
        )
    }

    pub fn lines(&self) -> String {
        let mut out: Vec<String> = Vec::new();
        for s in self.shapes() {
            let mut all = keys(s.needs, false);
            if !s.may.is_empty() {
                all = format!("{all},{}", keys(s.may, true));
            }
            let name = s.kind.name();
            out.push(format!(r#"{{"kind":"{name}",{all}}} {}"#, s.what));
        }
        for (kind, names) in self.handles() {
            let (name, fields, alike) = (kind.name(), changeable(kind), alike(kind));
            if !fields.is_empty() {
                out.push(format!(
                    r#"{{"kind":"change","id":"{}",{}}} make one {name} different; give only what changes"#,
                    names.join("|"),
                    keys(fields, true),
                ));
            }
            if !alike.is_empty() {
                out.push(format!(
                    r#"{{"kind":"change_all","what":"{name}","after","before",{}}} make every {name} in a stretch different"#,
                    keys(&alike, true),
                ));
            }
        }
        if let [(_, first), ..] = self.handles().as_slice() {
            out.push(format!(
                r#"{{"kind":"remove","id":"{}"}} delete one edit from the list; the video itself stays"#,
                first[0]
            ));
            out.push(format!(
                r#"{{"kind":"remove_all","what":"{}","after","before"}} delete every edit of one sort in a stretch"#,
                self.sorts().join("|")
            ));
        }
        out.join("\n")
    }

    pub fn fields(&self) -> Vec<Field> {
        let mut out: Vec<Field> = Vec::new();
        let shapes = self.shapes().flat_map(|s| s.needs.iter().chain(s.may));
        let changes = self
            .handles()
            .into_iter()
            .flat_map(|(k, _)| changeable(k).iter());
        for f in shapes.chain(changes) {
            if !out.contains(f) {
                out.push(*f);
            }
        }
        out
    }
}

fn keys(fields: &[Field], optional: bool) -> String {
    let mark = if optional { "?" } else { "" };
    fields
        .iter()
        .map(|f| format!("\"{}\"{mark}", f.name()))
        .collect::<Vec<_>>()
        .join(",")
}

// INVARIANT: one variant per first value, so an answer cannot name a change and leave out what
// changes.
fn changes(whom: Whom, fields: &[Field]) -> Vec<Node> {
    (0..fields.len())
        .map(|i| {
            let (needs, may) = (&fields[i..=i], &fields[i + 1..]);
            edit(ProposalKind::Change, whom, needs, may)
        })
        .collect()
}

fn edit(kind: ProposalKind, whom: Whom, needs: &[Field], may: &[Field]) -> Node {
    let own = |f: &Field| (f.name(), f.schema());
    let mut must = match whom {
        Whom::New => vec![("kind", one_of(&[kind.name()]))],
        Whom::One(ids) => vec![("kind", one_of(&[kind.name()])), ("id", one_of(ids))],
        Whom::All(sorts) => vec![
            ("kind", one_of(&[format!("{}{ALL}", kind.name())])),
            ("what", one_of(sorts)),
            ("after", typed("number")),
            ("before", typed("number")),
        ],
    };
    must.extend(needs.iter().map(own));
    must.push(("why", typed("string")));
    object(must, may.iter().map(own).collect())
}

#[cfg(test)]
#[path = "offer_tests.rs"]
mod tests;
