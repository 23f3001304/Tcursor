use super::names::{self, Match, Want};
use super::Eyes;
use crate::shoot::page::thing::{Sort, Thing};
use crate::shoot::run::stage::Stage;
use crate::shoot::steps::never;

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub thing: Thing,
    // The exact place, when the picture led. Otherwise anywhere on the thing.
    pub at: Option<[f32; 2]>,
}

// How much of the picture the second, closer look takes in, across and down.
const CLOSER: f32 = 0.4;

// Asks the model twice: for the place, and with a cut-out around it for the exact point.
fn point(
    stage: &mut dyn Stage,
    eyes: &mut dyn Eyes,
    what: &str,
) -> Result<Option<[f32; 2]>, String> {
    let whole = stage.view(None)?;
    let Some(first) = eyes.find(&whole, what)? else {
        return Ok(None);
    };
    let from = first.map(|v| (v - CLOSER / 2.0).clamp(0.0, 1.0 - CLOSER));
    let part = stage.view(Some([from[0], from[1], CLOSER, CLOSER]))?;
    let second = eyes.find(&part, what)?;
    let at = second.map_or(first, |p| [0, 1].map(|i| from[i] + p[i] * CLOSER));
    let size = stage.size();
    Ok(Some([0, 1].map(|i| at[i].clamp(0.0, 0.999) * size[i])))
}

fn fits(t: &Thing, want: Want) -> bool {
    match want {
        Want::Fill => t.sort == Sort::Field,
        // On a drawing only the picture knows what can be pressed.
        Want::Press => t.usable() || matches!(t.sort, Sort::Picture | Sort::Part),
        Want::See => true,
    }
}

// Finds what a step names. The names of the page come first, the picture decides between equal ones and
// leads where there are no names. `other` leaves out the first way, because it did not work.
pub fn locate(
    stage: &mut dyn Stage,
    eyes: &mut dyn Eyes,
    what: &str,
    want: Want,
    other: bool,
) -> Result<Found, String> {
    let things = stage.things()?;
    let size = stage.size();
    let named = names::find(&things, what, want, size);
    let by_name = |i: usize| Found {
        thing: things[i].clone(),
        at: None,
    };
    if let (Match::One(i), false) = (&named, other) {
        return Ok(by_name(*i));
    }
    let mut seen = None;
    if let Some(at) = point(stage, eyes, what)? {
        seen = stage
            .under(at)?
            .filter(|t| fits(t, want))
            .map(|thing| Found {
                thing,
                at: Some(at),
            });
    }
    match (named, seen) {
        // INVARIANT: names of the page weigh more than a point of the model on something else.
        (Match::Several(all), Some(s)) if !other => {
            let same = all.iter().find(|i| things[**i].id == s.thing.id);
            Ok(by_name(*same.unwrap_or(&all[0])))
        }
        // A point on a field is no button, even when the button did nothing.
        (Match::One(i), Some(s))
            if (s.thing.sort == Sort::Field) != (things[i].sort == Sort::Field) =>
        {
            Ok(by_name(i))
        }
        (_, Some(s)) => {
            never::drawn(&s.thing, &names::bare(what))?;
            Ok(s)
        }
        (Match::One(i), None) => Ok(by_name(i)),
        // The second of them, when the first one did nothing.
        (Match::Several(all), None) => Ok(by_name(all[usize::from(other).min(all.len() - 1)])),
        (Match::None, None) => {
            let there = names::some(&things, want, size);
            let there = match there.is_empty() {
                true => String::new(),
                false => format!(" What can be seen: {there}."),
            };
            Err(format!("There is no \"{what}\" to be found.{there}"))
        }
    }
}

#[cfg(test)]
#[path = "look_tests.rs"]
mod tests;
