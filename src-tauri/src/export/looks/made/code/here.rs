use crate::edit::made::check::ReadPart;
use crate::edit::made::names::{EVERY, FLASH, ON_SHEET, SEEN, WORD};
use crate::edit::made::parts::Stage;
use crate::edit::made::Made;

const WINDOW: [&str; 4] = ["wx", "wy", "edge", "win_edge"];

fn names(all: &[String]) -> Vec<&str> {
    all.iter().map(String::as_str).collect()
}

// Everything the formulas can ask for, as `Here`, and what fills it in: `begin` with what is the same for
// the whole frame, `here_at` or `here_on` with the place, and `later` with the steps that need a colour.
// INVARIANT: the numbers of `EVERY` lie in the rows behind the tones, in their order. `values.rs` puts them.
pub fn here(m: &Made, read: &ReadPart) -> String {
    let mut out = String::from("struct Here {\n");
    let steps = read.steps.iter().map(|s| &s.0);
    let on_sheet = ON_SHEET.map(String::from);
    let mut all: Vec<&String> = read.colour.iter().chain(steps).chain(&on_sheet).collect();
    all.sort();
    all.dedup();
    all.iter().for_each(|n| out += &format!("  n_{n}: f32,\n"));
    let seen = SEEN.iter().filter(|n| !all.iter().any(|a| a == *n));
    seen.for_each(|n| out += &format!("  n_{n}: f32,\n"));
    out += "}\nfn every(i: i32) -> f32 { return u.pts[6 + i / 4][i % 4]; }\n";
    out += "fn begin() -> Here {\n  var h: Here;\n";
    let every = EVERY.iter().enumerate().filter(|(_, n)| read.uses(n));
    every.for_each(|(i, n)| out += &format!("  h.n_{n} = every({i});\n"));
    let rows = [
        "19].x", "20].x", "20].y", "20].z", "20].w", "21].x", "21].y", "21].z",
    ];
    let own = WORD.iter().zip(rows);
    let own = own.filter(|(n, _)| m.word.is_some() && read.uses(n));
    own.for_each(|(n, at)| out += &format!("  h.n_{n} = u.pts[{at};\n"));
    if read.uses(FLASH[0]) {
        out += &format!("  h.n_{} = u.pts[22].x;\n", FLASH[0]);
    }
    let knobs = m.knobs.iter().enumerate();
    knobs.for_each(|(i, k)| out += &format!("  h.n_{} = opt({i});\n", k.key));
    out += "  return h;\n}\n";
    for (name, f, stage) in &read.steps {
        // A step knows only the ones before it, and they lie in the order in which they were read.
        let all = match stage {
            Stage::Colour => &read.colour,
            _ => &read.place,
        };
        out += &f.wgsl_of_here(&format!("s_{name}"), &names(all));
    }
    for (stage, called) in [(Stage::Place, "early"), (Stage::Colour, "later")] {
        out += &format!("fn {called}(a: Here) -> Here {{\n  var h = a;\n");
        let own = read.steps.iter().filter(|s| s.2 == stage);
        own.for_each(|(n, ..)| out += &format!("  h.n_{n} = s_{n}(h);\n"));
        out += "  return h;\n}\n";
    }
    let on_window = WINDOW.iter().any(|n| read.uses(n));
    out + &super::flag("ON_WINDOW", on_window) + &super::flag("NEAR", read.uses("near"))
}
