use super::names::{
    everywhere, with, CORNER, EVERY, FLASH, FLASH_KNOWS, ON_SHEET, POINT, SEEN, WORD,
};
use super::parts::{for_words, of_letters, Given, Part, Stage};
use super::{Made, MAX_KNOBS, MAX_PASSES};
use crate::export::looks::core::formula::{Formula, FUNS, PICTURE};

const MOST_STEPS: usize = 40;

// The own steps of a part, one after the other: `a = x * 2; b = a + 1`.
pub fn steps(text: &str) -> Result<Vec<(String, String)>, String> {
    let all = text.split(';').map(str::trim).filter(|s| !s.is_empty());
    let one = |s: &str| {
        let (name, f) = s
            .split_once('=')
            .ok_or_else(|| format!("\"{s}\" is not written as name = value"))?;
        Ok((name.trim().to_string(), f.trim().to_string()))
    };
    all.map(one).collect()
}

pub struct Read {
    pub key: &'static str,
    pub f: Formula,
    pub stage: Stage,
}

// All formulas of one part, read. The names a formula knows are those of its stage, then the knobs, then
// the part's own steps that are worked out before it.
pub struct ReadPart {
    // The names of the place, and of the colour, both with the knobs and the own steps they know.
    pub place: Vec<String>,
    pub colour: Vec<String>,
    // How many names come before the own steps.
    pub given: [usize; 2],
    pub steps: Vec<(String, Formula, Stage)>,
    pub all: Vec<Read>,
}

impl ReadPart {
    pub fn get(&self, key: &str) -> Option<&Read> {
        self.all.iter().find(|r| r.key == key)
    }

    // Whether how much is shown depends on where the words are.
    pub fn shown_by_ink(&self) -> bool {
        let mut by: Vec<usize> = self
            .colour
            .iter()
            .position(|n| n == "ink")
            .into_iter()
            .collect();
        for (i, (_, f, stage)) in self.steps.iter().enumerate() {
            if *stage == Stage::Colour && by.iter().any(|b| f.uses(*b)) {
                by.push(self.given[1] + i);
            }
        }
        let show = self.get("show");
        show.is_some_and(|r| by.iter().any(|b| r.f.uses(*b)))
    }

    pub fn uses(&self, name: &str) -> bool {
        let at = |names: &[String]| names.iter().position(|n| n == name);
        let (place, colour) = (at(&self.place), at(&self.colour));
        let has = |f: &Formula, stage: Stage| {
            let i = if stage == Stage::Colour {
                colour
            } else {
                place
            };
            i.is_some_and(|i| f.uses(i))
        };
        self.all.iter().any(|r| has(&r.f, r.stage)) || self.steps.iter().any(|s| has(&s.1, s.2))
    }
}

fn refs(all: &[String]) -> Vec<&str> {
    all.iter().map(String::as_str).collect()
}

fn name_ok(name: &str) -> bool {
    let mut c = name.chars();
    let first = c.next().is_some_and(|c| c.is_ascii_alphabetic());
    first && name.len() <= 20 && c.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

// A name that nothing else has, so that it always means the same.
fn free(name: &str, taken: &[String]) -> Result<(), String> {
    if !name_ok(name) {
        return Err(format!(
            "\"{name}\" cannot be a name: use up to 20 letters, digits and _"
        ));
    }
    let known = taken.iter().any(|t| t == name) || ["pi", "tau"].contains(&name);
    if known || FUNS.iter().chain(&PICTURE).any(|f| f.0 == name) {
        return Err(format!("\"{name}\" already means something else"));
    }
    Ok(())
}

fn read(
    way: &str,
    (place, seen): (Vec<&str>, &[&str]),
    own: &str,
    all: &[Given],
) -> Result<ReadPart, String> {
    let to = |v: Vec<&str>| -> Vec<String> { v.into_iter().map(String::from).collect() };
    let colour = to(with(&[&place, seen], &[]));
    let place = to(place);
    let given = [place.len(), colour.len()];
    let mut out = ReadPart {
        place,
        colour,
        given,
        steps: Vec::new(),
        all: Vec::new(),
    };
    let no =
        |key: &str, why: String| format!("The formula \"{key}\" of {way} makes no sense: {why}.");
    let own = steps(own).map_err(|why| no("with", why))?;
    if own.len() > MOST_STEPS {
        return Err(no("with", format!("it has more than {MOST_STEPS} steps")));
    }
    for (name, text) in own {
        free(&name, &out.colour).map_err(|why| no("with", why))?;
        // A step that needs what is seen is worked out late, and only the colours know it.
        let early = Formula::seeing(&text, &refs(&out.place));
        let (f, stage) = match early {
            Ok(f) => (f, Stage::Place),
            Err(_) => {
                let late = Formula::seeing(&text, &refs(&out.colour));
                (late.map_err(|why| no("with", why))?, Stage::Colour)
            }
        };
        if stage == Stage::Place {
            out.place.push(name.clone());
        }
        out.colour.push(name.clone());
        out.steps.push((name, f, stage));
    }
    for &(key, text, stage) in all.iter().filter(|a| !a.1.trim().is_empty()) {
        let made = match stage {
            Stage::Frame => Formula::read(text, &refs(&out.place)),
            Stage::Place => Formula::seeing(text, &refs(&out.place)),
            Stage::Colour => Formula::seeing(text, &refs(&out.colour)),
        };
        let f = made.map_err(|why| no(key, why))?;
        out.all.push(Read { key, f, stage });
    }
    Ok(out)
}

pub fn read_part(m: &Made, nth: usize) -> Result<ReadPart, String> {
    let (knobs, every) = (m.knob_keys(), everywhere(m));
    let way = format!("part {}", nth + 1);
    match &m.parts[nth] {
        Part::Pixels(p) => {
            let place = with(&[&every, &POINT], &knobs);
            let once: Vec<Given> = p
                .formulas()
                .into_iter()
                .filter(|f| f.2 == Stage::Frame)
                .collect();
            read(&way, (with(&[&every], &knobs), &[]), "", &once)?;
            read(&way, (place, &SEEN), &p.with, &p.formulas())
        }
        Part::Sheets(s) => {
            // The letters lie on a sheet of their own, which only pixels can look at.
            let own = |f: &&str| of_letters(f) || (m.word.is_some() && for_words(f));
            if m.parts[nth].formulas().iter().any(own) {
                return Err(format!(
                    "The sheets of {way} cannot look at letters: use a part with \"pixels\"."
                ));
            }
            let place = with(&[&every, &CORNER], &knobs);
            let seen = with(&[&ON_SHEET, &SEEN], &[]);
            let all: Vec<Given> = s.places().into_iter().chain(s.colours()).collect();
            let out = read(&way, (place, &seen), &s.with, &all)?;
            // These are worked out once for a frame, where there is no sheet and no corner yet.
            read(&way, (with(&[&every], &knobs), &[]), "", &s.frame())?;
            Ok(out)
        }
    }
}

// The formula of the flashes, if there is one.
pub fn read_flash(m: &Made) -> Option<Result<Formula, String>> {
    let names = with(&[&FLASH_KNOWS], &m.knob_keys());
    let read = || Formula::read(&m.flash, &names);
    m.flashes()
        .then(|| read().map_err(|why| format!("The formula \"flash\" makes no sense: {why}.")))
}

// What a frame needs before it is drawn: where the camera is and how large the sheets are, or whether pixels
// are drawn from four each.
pub fn read_frame(m: &Made, nth: usize) -> Vec<Option<Formula>> {
    let all: Vec<Given> = match &m.parts[nth] {
        Part::Pixels(p) => p
            .formulas()
            .into_iter()
            .filter(|f| f.2 == Stage::Frame)
            .collect(),
        Part::Sheets(s) => s.frame().to_vec(),
    };
    let names = with(&[&everywhere(m)], &m.knob_keys());
    let one = |f: &Given| {
        (!f.1.trim().is_empty())
            .then(|| Formula::read(f.1, &names).ok())
            .flatten()
    };
    all.iter().map(one).collect()
}

fn check_word(m: &Made) -> Result<(), String> {
    let asks = |p: &Part| p.formulas().iter().any(|f| of_letters(f));
    let why = match &m.word {
        None if m.parts.iter().any(asks) => {
            "\"letter_at\" and \"word_hole\" need a word: {\"word\": {\"text\": \"Go\"}}."
        }
        Some(w) if w.text.trim().is_empty() => "its \"word\" has no \"text\".",
        Some(_) if m.on_words() => {
            "an effect on the words of a text cannot have a \"word\" of its own."
        }
        _ => return Ok(()),
    };
    Err(why.into())
}

// Whether the whole effect can be worked out. If not, which formula is wrong and why, in words that a
// person or a model can act on.
pub fn check(m: &Made) -> Result<(), String> {
    if m.parts.is_empty() {
        return Err(
            "an effect needs at least one part, such as {\"pixels\": {\"gain\": \"1.2\"}}.".into(),
        );
    }
    if m.parts.len() > MAX_PASSES {
        return Err(format!("an effect has at most {MAX_PASSES} parts."));
    }
    if m.knobs.len() > MAX_KNOBS {
        return Err(format!("an effect has at most {MAX_KNOBS} knobs."));
    }
    check_word(m)?;
    let word: &[&str] = if m.word.is_some() { &WORD } else { &[] };
    let flash: &[&str] = if m.flashes() { &FLASH } else { &[] };
    let all = with(
        &[&EVERY, flash, word, &POINT, &SEEN, &CORNER, &ON_SHEET],
        &[],
    );
    let mut taken: Vec<String> = all.into_iter().map(String::from).collect();
    for k in &m.knobs {
        free(&k.key, &taken).map_err(|why| format!("A knob has no good key: {why}."))?;
        taken.push(k.key.clone());
    }
    read_flash(m).transpose()?;
    (0..m.parts.len()).try_for_each(|i| read_part(m, i).map(|_| ()))
}
