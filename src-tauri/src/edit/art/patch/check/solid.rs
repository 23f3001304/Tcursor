use super::Sheet;
use crate::edit::art::part::film::{film, SIGN};
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::stage::copy;
use crate::edit::art::part::Part;
use crate::edit::art::ready::photos::{photo, PHOTOS};
use crate::shelf::{asset, drawing};

// How deep drawings lie in drawings at most.
const DEEP: u8 = 4;

// A part in a stage that is only there on paper, also in the drawings from the shelf that stand in it.
pub fn paper(p: &Part, deep: u8) -> Option<String> {
    match p.kind {
        Kind::Chart | Kind::Link | Kind::Paper => Some(p.id.clone()),
        Kind::Stage if deep == 0 => Some(p.id.clone()),
        Kind::Picture if deep < DEEP => {
            let art = drawing(&p.asset)?;
            let flat = art.parts.iter().find_map(|q| paper(q, deep + 1))?;
            Some(format!("{}\" with its \"{flat}", p.id))
        }
        Kind::Graphic if deep < DEEP => {
            let art = p.art.as_deref()?;
            let flat = art.parts.iter().find_map(|q| paper(q, deep + 1))?;
            Some(format!("{}\" with its \"{flat}", p.id))
        }
        _ => p.parts.iter().find_map(|q| paper(q, deep)),
    }
}

fn holds(p: &Part, name: &str) -> bool {
    let id = copy(name).0;
    p.parts.iter().any(|q| q.id == id || holds(q, id))
}

// Whether everything exists that the space around a part speaks of.
pub fn space(sheet: &Sheet, p: &Part) -> Result<(), String> {
    let s = &p.solid;
    let at = |key: &str, e: String| format!("\"{}.{key}\": {e}", p.id);
    if let Some(c) = &s.cut {
        sheet.colour(&c.fill).map_err(|e| at("cut.fill", e))?;
    }
    if let Some(f) = &s.floor {
        sheet.colour(&f.fill).map_err(|e| at("floor.fill", e))?;
    }
    if s.stream.is_some() && p.along.is_empty() {
        let why = "it needs \"along\": the id of a line or a path to ride on";
        return Err(at("stream", why.into()));
    }
    if let Some(pin) = &s.pin {
        for (key, tone) in [("pin.line", &pin.line), ("pin.plate", &pin.plate)] {
            sheet.colour(tone).map_err(|e| at(key, e))?;
        }
        let all = sheet.art.all();
        let mut stages = all
            .iter()
            .enumerate()
            .filter(|(_, q)| q.kind == Kind::Stage);
        let Some((nth, _)) = stages.find(|(_, q)| q.id == pin.to || holds(q, &pin.to)) else {
            let why = format!("there is no stage with a part \"{}\"", pin.to);
            return Err(at("pin.to", why));
        };
        let within = all.iter().any(|q| q.kind == Kind::Stage && holds(q, &p.id));
        if within || all.iter().position(|q| q.id == p.id) < Some(nth) {
            let why = "only what lies flat on the sheet can be pinned. Put it after the stage";
            return Err(at("pin", why.into()));
        }
    }
    let Some(e) = &s.eye else { return Ok(()) };
    let views = e.views.iter().map(|v| ("eye.views.on", &v.on));
    for (key, id) in [("eye.on", &e.on), ("eye.sharp", &e.sharp)]
        .into_iter()
        .chain(views)
    {
        if !id.is_empty() && *id != p.id && !holds(p, id) {
            return Err(at(key, format!("there is no part \"{id}\" in it")));
        }
    }
    Ok(())
}

// Whether a name with the sign of what TCursor itself brings stands for anything.
pub fn brought(asset: &str) -> Result<(), String> {
    if !asset.starts_with(SIGN) || film(asset).is_some() || photo(asset).is_some() {
        return Ok(());
    }
    let own: Vec<&str> = PHOTOS.iter().map(|p| p.id).collect();
    Err(format!(
        "there is no picture \"{asset}\". Of the recording there are @screen, @cam and a moment by its second, as @12.5. Photos that come with TCursor: {}",
        own.join(", ")
    ))
}

// Whether a model has the movement and the parts that are asked of it.
pub fn figure(p: &Part) -> Result<(), String> {
    brought(&p.asset).map_err(|e| format!("\"{}.asset\": {e}", p.id))?;
    let s = &p.solid;
    if s.act.is_empty() && s.joints.is_empty() {
        return Ok(());
    }
    let Some(a) = asset(&p.asset) else {
        return Ok(());
    };
    let has = |all: &[String], name: &str| {
        let name = name.trim().to_lowercase();
        all.iter().any(|n| n.to_lowercase().contains(&name))
    };
    let none = |key: &str, name: &str, all: &[String]| {
        let all = match all.is_empty() {
            true => "It has none".to_string(),
            false => format!("There are {}", all.join(", ")),
        };
        Err(format!(
            "\"{}.{key}\": there is no \"{name}\" in it. {all}",
            p.id
        ))
    };
    if !s.act.is_empty() && !has(&a.moves, &s.act) {
        return none("act", &s.act, &a.moves);
    }
    let exact = |name: &str| a.parts.iter().any(|n| n.eq_ignore_ascii_case(name));
    match s.joints.keys().find(|k| !exact(k)) {
        Some(k) => none("joints", k, &a.parts),
        None => Ok(()),
    }
}
