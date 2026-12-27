mod here;
mod pixels;
mod sheets;

use crate::edit::made::check::{read_part, ReadPart};
use crate::edit::made::parts::Part;
use crate::edit::made::Made;
use crate::export::looks::core::formula::help;
pub use sheets::shown;

// The shader code for one part of an effect, laid behind the section `made`: its formulas as functions, and
// constants that say which of them there are.
pub fn code(m: &Made, nth: usize) -> Result<String, String> {
    let read = read_part(m, nth)?;
    let mut out = help();
    out += &here::here(m, &read);
    out += &match &m.parts[nth] {
        Part::Pixels(p) => pixels::pixels(m, nth, p, &read),
        Part::Sheets(s) => sheets::sheets(m, nth, s, &read),
    };
    Ok(out)
}

// A function for every key of a part: its formula, or what it is without one.
fn functions(read: &ReadPart, usual: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for (key, none) in usual {
        out += &match read.get(key) {
            Some(r) => {
                let names = match r.stage {
                    crate::edit::made::parts::Stage::Colour => &read.colour,
                    _ => &read.place,
                };
                let names: Vec<&str> = names.iter().map(String::as_str).collect();
                r.f.wgsl_of_here(&format!("m_{key}"), &names)
            }
            None => format!("fn m_{key}(h: Here) -> f32 {{ return {none}; }}\n"),
        };
    }
    out
}

// How much of a part is seen when it does not say so: all of it when it comes and goes by itself, and
// otherwise as far as the effect is in.
fn shows(read: &ReadPart) -> &'static str {
    match read.uses("p") || read.uses("k") {
        true => "1.0",
        false => "every(3)",
    }
}

fn flag(name: &str, v: bool) -> String {
    format!("const {name} = {v};\n")
}
