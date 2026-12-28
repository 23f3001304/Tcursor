use super::{Reply, Tool};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::ops::kinds::{may, Kind};
use crate::ai::director::ops::read::Args;
use crate::edit::art::ready::photos::PHOTOS;
use crate::export::preview::jpeg_encode;
use crate::shelf::{self, add, Asset, Image};
use std::collections::BTreeSet;

const MOST: usize = 60;
const MOST_NAMES: usize = 40;
const SIDE: usize = 720;
// What is see-through is seen on this grey.
const GROUND: f32 = 150.0;

pub const LIST_ASSETS: Tool = Tool {
    name: "list_assets",
    title: "Looking at your assets",
    say: "What the user has added for graphics: pictures, characters, logos, moving pictures, drawings and 3D models, with the id each is used by. With an id it shows that one. A picture goes into a graphic as a part with kind picture and asset; a drawing can also be begun from with like, and then all its parts are yours to move. A 3D model is a picture part too, in a stage or on its own: act names one of its movements, joints moves its parts.",
    timed: false,
    fields: &[may("id", Kind::Words(64), "The one to look at.")],
    run: assets,
};

pub(super) fn said(a: &Asset) -> String {
    let [w, h] = a.size.map(|v| v.round());
    let more = match a.kind {
        shelf::Kind::Picture => "picture".to_string(),
        shelf::Kind::Moving => format!("moving picture, {:.1} s, then again", a.secs()),
        shelf::Kind::Drawing | shelf::Kind::Model => {
            let names: Vec<&str> = a
                .parts
                .iter()
                .take(MOST_NAMES)
                .map(String::as_str)
                .collect();
            let rest = a.parts.len() - names.len();
            let rest = if rest > 0 {
                format!(" and {rest} more")
            } else {
                String::new()
            };
            let what = match a.kind {
                shelf::Kind::Model => "3D model",
                _ => "drawing",
            };
            let moves = match a.moves.is_empty() {
                true => String::new(),
                false => format!(", and it can {}", a.moves.join(", ")),
            };
            format!("{what} with the parts {}{rest}{moves}", names.join(", "))
        }
    };
    let made = a.made.as_ref().map_or(String::new(), |m| {
        let seed = m.ask.seed.map_or(String::new(), |s| format!(", seed {s}"));
        format!(", made from \"{}\"{seed}", m.ask.say)
    });
    format!("{}: \"{}\", {w} x {h}, {more}{made}", a.id, a.name)
}

// Small enough to be sent, on a plain ground.
pub(super) fn seen(of: &Image) -> Option<Vec<u8>> {
    let [w, h] = of.size;
    let k = (SIDE as f32 / w.max(h).max(1) as f32).min(1.0);
    let [tw, th] = [w, h].map(|v| ((v as f32 * k) as usize).max(1));
    let mut out = Vec::with_capacity(tw * th * 4);
    for y in 0..th {
        for x in 0..tw {
            let at = (y * h / th * w + x * w / tw) * 4;
            let p = of.data.get(at..at + 4)?;
            let under = GROUND * (1.0 - p[3] as f32 / 255.0);
            let tone = |v: u8| (v as f32 + under).min(255.0) as u8;
            out.extend([tone(p[2]), tone(p[1]), tone(p[0]), 255]);
        }
    }
    jpeg_encode(&out, tw as u32, th as u32).ok()
}

fn assets(_: &mut Workspace, a: &Args) -> Result<Reply, String> {
    if let Some(id) = a.text("id") {
        let one = shelf::asset(&id).ok_or_else(|| format!("There is no asset \"{id}\""))?;
        let picture = shelf::image(&id, 0.0).and_then(|(_, i)| seen(&i));
        let mut reply = Reply::text(said(&one));
        if picture.is_none() {
            reply.text += ". Put it into a graphic and look at it with see.";
        }
        reply.pictures.extend(picture);
        return Ok(reply);
    }
    let mut known = BTreeSet::new();
    let all = shelf::near().into_iter().flat_map(|root| add::list(&root));
    let all: Vec<Asset> = all.filter(|a| known.insert(a.id.clone())).collect();
    let mut lines: Vec<String> = all.iter().take(MOST).map(said).collect();
    if all.is_empty() {
        lines.push("The user has added nothing yet.".into());
    }
    if all.len() > MOST {
        lines.push(format!("and {} older ones", all.len() - MOST));
    }
    lines.push("\nPhotos that come with TCursor, for a page, a card or a mood when nothing of the user or made by you fits better:".into());
    let said = |cut: bool| {
        let all = PHOTOS.iter().filter(move |p| p.cut == cut);
        all.map(|p| format!("{}: {}", p.id, p.say))
    };
    lines.extend(said(false));
    lines.push("\nSingle things without a ground, real ones, that come with TCursor too. They can turn, fly, stand in front of words or take the place of each other:".into());
    lines.extend(said(true));
    Ok(Reply::text(lines.join("\n")))
}
