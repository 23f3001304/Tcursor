use crate::edit::art::part::film::{film, SIGN};
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::Part;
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
        _ => p.parts.iter().find_map(|q| paper(q, deep)),
    }
}

// Whether a model has the movement and the parts that are asked of it.
pub fn figure(p: &Part) -> Result<(), String> {
    if p.asset.starts_with(SIGN) && film(&p.asset).is_none() {
        return Err(format!(
            "\"{}.asset\": \"{}\" is no picture of the recording. There are @screen, @cam and a moment by its second, as @12.5",
            p.id, p.asset
        ));
    }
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
