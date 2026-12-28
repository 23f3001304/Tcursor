use crate::edit::art::num::{Num, BEATS_DEEP, MAX_BEATS, NAMES};
use crate::edit::art::part::kinds::{Many, MAX_COPIES};
use crate::edit::art::part::Part;
use crate::edit::art::row::Row;
use crate::edit::art::Art;
use crate::export::looks::core::formula::Formula;

// Its beats: names that a formula can hold, and what stands behind them.
pub fn beats(art: &Art) -> Result<(), String> {
    if art.beats.len() > MAX_BEATS {
        return Err(format!("it has more than {MAX_BEATS} beats"));
    }
    for (name, n) in &art.beats {
        let at = |e: String| format!("\"beats.{name}\": {e}");
        let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let fine = name.starts_with(|c: char| c.is_ascii_alphabetic()) && name.chars().all(word);
        if !fine || ["u", "pi", "tau"].contains(&name.as_str()) || NAMES.contains(&name.as_str()) {
            return Err(at("give it another name, one plain word".into()));
        }
        n.check(&art.names(false)).map_err(at)?;
        if deep(art, name, 0) >= BEATS_DEEP {
            return Err(at(format!(
                "it goes around in a circle, or builds on more than {} others in a row",
                BEATS_DEEP - 1
            )));
        }
    }
    Ok(())
}

// How many beats this one builds on, one behind the other.
fn deep(art: &Art, name: &str, so_far: usize) -> usize {
    let names = art.names(false);
    let read = match art.beats.get(name) {
        Some(Num::Says(f)) if so_far < BEATS_DEEP => Formula::drawing(f, &names).ok(),
        _ => None,
    };
    let Some(f) = read else { return so_far };
    let used = (NAMES.len()..names.len()).filter(|i| f.uses(*i));
    used.map(|i| deep(art, names[i], so_far + 1))
        .max()
        .unwrap_or(so_far)
}

pub fn copies(m: &Many, rows: &[Row]) -> Result<(), String> {
    let n = m.count(rows);
    if n <= MAX_COPIES as usize {
        return Ok(());
    }
    let units = m.units.max(1.0) * n as f32 / MAX_COPIES as f32 * 1.5;
    Err(format!(
        "{n} copies are too many, {MAX_COPIES} is the most. Let one stand for more, such as \"units\": {}",
        units.ceil()
    ))
}

// The way of a line, or of both edges of a band.
pub fn line(art: &Art, p: &Part) -> Result<(), String> {
    match p.curve.len() {
        0 if p.points.len() < 2 => Err("a line needs at least two \"points\", or a curve".into()),
        0 => Ok(()),
        2..=4 => {
            let names = art.names(true);
            let read = |f: &String| Formula::drawing(f, &names).map(|_| ());
            p.curve.iter().try_for_each(read)
        }
        _ => Err("it takes two formulas, across and down, and one or two more for the other edge of a band".into()),
    }
}

#[cfg(test)]
#[path = "led_tests.rs"]
mod tests;
