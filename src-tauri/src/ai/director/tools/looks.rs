use super::{drawings, Reply, Tool};
use crate::ai::director::draft::blocks::name_of;
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::ops::build::{style, takes};
use crate::ai::director::ops::kinds::{may, Kind};
use crate::ai::director::ops::near::or_near;
use crate::ai::director::ops::read::Args;
use crate::edit::art::GRAPHIC;
use crate::edit::look::LookValue;
use crate::edit::made::recipes::{self, Ready};
use crate::edit::made::{is_made, Knob};
use crate::edit::words::{self, FREE_TEXT};
use crate::export::looks::catalog::{catalog, Entry, Need, Setting};

pub const LIST_LOOKS: Tool = Tool {
    name: "list_looks",
    title: "Looking through the effects",
    say: "The effects that can be laid on the video. Without a group: every group with the names in it, and the ready-made mixes. With a group: every effect in it, what it does, how long it runs, what it needs, and its settings.",
    timed: false,
    fields: &[may(
        "group",
        Kind::Words(40),
        "depth, clicks, movement, light, point-out, words, business or mixes; for the op effect changes, grids, blocks, letters, stage, print, glass or space; for the op text texts, type, material, lit, apart, moving, layout, interface, screen or deep; for the op graphic graphics; for the op style: style.",
    )],
    run: list,
};

// Groups that are neither of the catalogue nor of the ready-made effects.
const ALONE: [&str; 4] = ["texts", "graphics", "mixes", "style"];

fn first(v: &LookValue) -> String {
    match v {
        LookValue::Amount(a) => format!("{a}"),
        LookValue::Word(w) => format!("\"{w}\""),
    }
}

fn setting(s: &Setting) -> String {
    let when = s
        .when
        .as_ref()
        .map_or(String::new(), |w| format!(", only with {} {}", w.key, w.is));
    format!(
        "  {}: {}; {} unless set{when}",
        s.key,
        takes(s),
        first(&s.first)
    )
}

fn entry(e: &Entry) -> String {
    let needs: Vec<&str> = e
        .needs
        .iter()
        .map(|n| match n {
            Need::Rect => "box",
            Need::Parts => "parts",
            Need::Stills => "moments",
        })
        .collect();
    let mut head = format!(
        "{}: {} Place {}, about {} s",
        e.key,
        e.say,
        name_of(&e.place),
        e.secs
    );
    if e.whole {
        head += ", can be whole";
    }
    if !needs.is_empty() {
        head += &format!(", needs {}", needs.join(" and "));
    }
    std::iter::once(head)
        .chain(e.set.iter().map(setting))
        .collect::<Vec<_>>()
        .join("\n")
}

fn mixes() -> String {
    let all = catalog().mixes.iter().map(|m| {
        let parts: Vec<&str> = m.parts.iter().map(|p| p.look.as_str()).collect();
        format!("{}: {} ({})", m.key, m.say, parts.join(", "))
    });
    all.collect::<Vec<_>>().join("\n")
}

// Those that hold what is written are made with ops of their own.
fn listed(e: &Entry) -> bool {
    e.key != FREE_TEXT && e.key != GRAPHIC && !is_made(&e.key)
}

fn knob(k: &Knob) -> String {
    if !k.names.is_empty() {
        let all = k.names.iter().enumerate().map(|(i, n)| format!("{i} {n}"));
        return format!(
            "{} ({}), {}",
            k.key,
            all.collect::<Vec<_>>().join(", "),
            k.at
        );
    }
    format!("{} {} to {}, {}", k.key, k.from, k.to, k.at)
}

fn own(r: &Ready) -> String {
    let knobs: Vec<String> = r.made.knobs.iter().map(knob).collect();
    let head = format!("{}: {} About {} s", r.key, r.say, r.secs);
    if knobs.is_empty() {
        return head;
    }
    format!("{head}. Sliders: {}", knobs.join("; "))
}

fn owns(group: &str) -> Vec<String> {
    let all = recipes::ready().all.iter();
    all.filter(|r| r.group == group).map(own).collect()
}

// A group of texts: whole ones, and those whose letters an effect draws.
fn of_text(group: &str) -> Option<String> {
    let texts = words::recipes::recipes().texts.iter();
    let texts: Vec<String> = texts
        .filter(|t| t.group == group)
        .map(|t| format!("{}: {} About {} s", t.key, t.say, t.secs))
        .collect();
    let drawn = owns(group);
    let list = |how: &str, all: Vec<String>| {
        (!all.is_empty()).then(|| format!("{how}\n{}", all.join("\n")))
    };
    let parts = [
        list(
            "With the op text, as \"words\": {\"like\": key}, with your own text beside it:",
            texts,
        ),
        list(
            "With the op text, as \"made\": {\"like\": key}. A slider says from, to and its usual value:",
            drawn,
        ),
    ];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    let known = words::recipes::recipes().groups.iter();
    (known.map(|g| g.key.as_str()).any(|k| k == group) && !parts.is_empty())
        .then(|| parts.join("\n\n"))
}

fn text_keys() -> String {
    let r = words::recipes::recipes();
    let keys = |all: Vec<&str>| all.join(", ");
    let one = |g: &words::recipes::Group| {
        let texts = r.texts.iter().filter(|t| t.group == g.key);
        let drawn = recipes::ready().all.iter().filter(|q| q.group == g.key);
        let texts = keys(texts.map(|t| t.key.as_str()).collect());
        let drawn = keys(drawn.map(|q| q.key.as_str()).collect());
        match (texts.is_empty(), drawn.is_empty()) {
            (_, true) => format!("{}: {texts}", g.key),
            (true, _) => format!("{}: as made {drawn}", g.key),
            _ => format!("{}: {texts}; as made {drawn}", g.key),
        }
    };
    r.groups.iter().map(one).collect::<Vec<_>>().join("\n")
}

fn texts() -> String {
    let r = words::recipes::recipes();
    let list = |what: &str, all: &[words::recipes::Recipe]| {
        let all: Vec<String> = all
            .iter()
            .map(|r| format!("{}: {}", r.key, r.say))
            .collect();
        format!("{what}\n{}", all.join("\n"))
    };
    [
        format!(
            "Whole texts, for \"like\". Ask for a group to read what they do.\n{}",
            text_keys()
        ),
        list("Letters and grounds, for \"style\":", &r.styles),
        list("Movements, for \"motion\":", &r.motions),
        list("What letters are made of, for ink.stuff.look:", &r.textures),
    ]
    .join("\n\n")
}

fn ready_keys() -> String {
    let r = recipes::ready();
    let of = |g: &str| {
        let all = r.all.iter().filter(|q| q.group == g);
        all.map(|q| q.key.as_str()).collect::<Vec<_>>().join(", ")
    };
    let shared = &words::recipes::recipes().groups;
    let all: Vec<String> = r
        .groups
        .iter()
        .filter(|g| shared.iter().all(|s| s.key != g.key))
        .map(|g| format!("{}: {}", g.key, of(&g.key)))
        .collect();
    all.join("\n")
}

fn list(_: &mut Workspace, a: &Args) -> Result<Reply, String> {
    let c = catalog();
    let Some(group) = a.text("group") else {
        let groups = c.groups.iter().map(|g| {
            let keys: Vec<&str> = c
                .looks
                .iter()
                .filter(|e| e.group == g.key && listed(e))
                .map(|e| e.key.as_str())
                .collect();
            (g.key.as_str(), keys.join(", "))
        });
        let groups = groups.filter(|g| !g.1.is_empty());
        let groups: Vec<String> = groups.map(|(key, all)| format!("{key}: {all}")).collect();
        let groups = groups.join("\n");
        return Ok(Reply::text(format!(
            "For the op look:\n{groups}\n\nFor the op effect, and type for the op text, all of today's kind and free to change:\n{}\n\nFor the op text, whole ones to begin with:\n{}\n\nFor the op graphic, ask for graphics:\n{}\n\nMixes:\n{}\n\nAsk for a group to read what its effects do.",
            ready_keys(),
            text_keys(),
            drawings::keys(),
            mixes()
        )));
    };
    match group.as_str() {
        "mix" | "mixes" => return Ok(Reply::text(mixes())),
        "text" | "texts" => return Ok(Reply::text(texts())),
        "graphic" | "graphics" => return Ok(Reply::text(drawings::list())),
        "style" => return Ok(Reply::text(style::list())),
        _ => {}
    }
    if let Some(all) = of_text(&group) {
        return Ok(Reply::text(all));
    }
    let ready = owns(&group);
    if !ready.is_empty() {
        let how = match group.as_str() {
            "type" => "With the op text, as \"made\": {\"like\": key}",
            _ => "With the op effect, as \"like\"",
        };
        return Ok(Reply::text(format!(
            "{how}. A slider says from, to and its usual value.\n{}",
            ready.join("\n")
        )));
    }
    let of: Vec<String> = c
        .looks
        .iter()
        .filter(|e| e.group == group && listed(e))
        .map(entry)
        .collect();
    if of.is_empty() {
        let own = c.groups.iter().map(|g| g.key.as_str());
        let ready = recipes::ready().groups.iter().map(|g| g.key.as_str());
        let all: Vec<&str> = own.chain(ready).chain(ALONE).collect();
        let near = or_near(&group, all.iter().copied());
        let all = all.join(", ");
        return Err(format!(
            "There is no group \"{group}\".{near} The groups: {all}."
        ));
    }
    Ok(Reply::text(format!(
        "Effects can run together, also several of one place; only one change-over runs at a time.\n{}",
        of.join("\n")
    )))
}
