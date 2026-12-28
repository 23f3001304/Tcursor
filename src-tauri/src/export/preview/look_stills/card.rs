use crate::edit::art::ready::graphics::ready as ready_graphic;
use crate::edit::art::{self, Art, GRAPHIC};
use crate::edit::look::{Look, DEFAULT_STRENGTH};
use crate::edit::made::recipes::{named as ready_made, Ready};
use crate::edit::words::recipes::recipes as text_recipes;
use crate::edit::words::{self, Words, FREE_TEXT};
use crate::export::looks::catalog::{entry, Entry, Place};
use crate::shelf::asset;
use serde_json::json;

pub(crate) enum Of {
    Entry(&'static Entry),
    Own(Box<Look>),
}

// What one picture shows: a look of the catalogue, a ready-made effect, or a part of a free text.
pub(crate) struct Card {
    pub of: Of,
    pub secs: f32,
    // Where in it, in seconds.
    pub best: f32,
    pub click: bool,
    // The camera moves while it is taken.
    pub moves: bool,
}

const TEXT_SECS: f32 = 4.0;
const ASSET_SECS: f32 = 5.0;

fn drawn(like: &str, style: Option<&str>, secs: f32) -> Option<Card> {
    let mut said = json!({ "like": like });
    if let Some(style) = style {
        said["style"] = json!(style);
    }
    let art = art::patched(&Art::default(), &said).ok()?;
    let mut look = own(GRAPHIC, None, None);
    look.art = Some(Box::new(art));
    Some(Card {
        of: Of::Own(look),
        secs,
        best: secs * 0.62,
        click: false,
        moves: false,
    })
}

fn own(look: &str, made: Option<&Ready>, words: Option<Words>) -> Box<Look> {
    Box::new(Look {
        id: "look0".into(),
        look: look.into(),
        strength: DEFAULT_STRENGTH,
        art: None,
        words: words.map(Box::new),
        made: made.map(|r| Box::new(r.made.clone())),
        start_ms: 0,
        end_ms: 0,
        whole: false,
        set: Default::default(),
        rect: None,
        parts: Vec::new(),
        stills: Vec::new(),
        stand: Default::default(),
        only: None,
        layer: 0,
        flush: (false, false),
    })
}

// A long name in two lines, so that its letters are large enough to be seen on a card.
fn two_lines(name: &str) -> String {
    let gaps = name.match_indices(' ').map(|g| g.0);
    let middle = gaps.min_by_key(|i| (2 * i).abs_diff(name.len()));
    match middle.filter(|_| name.len() > 14) {
        Some(i) => format!("{}\n{}", &name[..i], &name[i + 1..]),
        None => name.into(),
    }
}

fn text_card(kind: &str, key: &str) -> Option<Card> {
    let all = text_recipes();
    let (list, change) = match kind {
        "text" => (&all.texts, json!({ "like": key })),
        "style" => (&all.styles, json!({ "style": key })),
        "motion" => (&all.motions, json!({ "motion": key })),
        "texture" => (
            &all.textures,
            json!({ "ink": { "stuff": { "look": key } } }),
        ),
        _ => return None,
    };
    let r = list.iter().find(|r| r.key == key)?;
    let first = Words {
        text: two_lines(&r.name),
        ..Words::default()
    };
    let words = words::patched(&first, &change).ok()?;
    let secs = if r.secs > 0.0 { r.secs } else { TEXT_SECS };
    let come = words
        .steps
        .iter()
        .filter(|s| !s.end)
        .map(|s| s.at + s.secs * 0.55 + s.spread);
    // Letters that only a formula moves come in the first half second.
    let moving = come.reduce(f32::max).unwrap_or(0.45).min(secs * 0.5);
    Some(Card {
        of: Of::Own(own(FREE_TEXT, None, Some(words))),
        secs,
        best: if kind == "motion" {
            moving
        } else {
            secs * r.best.unwrap_or(0.5)
        },
        click: false,
        moves: false,
    })
}

pub(crate) fn card(key: &str) -> Option<Card> {
    let mut way = key.split('/');
    match (way.next()?, way.next(), way.next()) {
        ("made", Some(key), None) => {
            let r = ready_made(key)?;
            let look = if r.words.is_some() {
                FREE_TEXT
            } else {
                r.made.on.look()
            };
            Some(Card {
                of: Of::Own(own(look, Some(r), r.words.clone())),
                secs: r.secs,
                best: r.secs * r.best,
                click: true,
                moves: r.made.looks_back(),
            })
        }
        (FREE_TEXT, Some(kind), Some(key)) => text_card(kind, key),
        (GRAPHIC, Some(key), style) => drawn(key, style, ready_graphic(key)?.secs),
        ("asset", Some(id), None) => drawn(id, None, asset(id).map(|_| ASSET_SECS)?),
        (key, None, None) => {
            let e = entry(key).filter(|e| e.place != Place::Blur)?;
            Some(Card {
                of: Of::Entry(e),
                secs: e.secs,
                best: e.best_secs(),
                click: e.place == Place::Click,
                moves: false,
            })
        }
        _ => None,
    }
}
