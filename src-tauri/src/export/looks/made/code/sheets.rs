use super::{flag, functions, shows};
use crate::edit::made::check::ReadPart;
use crate::edit::made::parts::{Of, Sheets, Under};
use crate::edit::made::{Made, On};

// What is really on the sheets: while one clip changes into another, no window stands for itself.
pub fn shown(m: &Made, s: &Sheets) -> Of {
    match (m.on, s.of) {
        (On::Cut, Of::Window | Of::Stills) => Of::Picture,
        (On::Cut, of) => of,
        (_, Of::Next) => Of::Picture,
        (_, of) => of,
    }
}

pub fn sheets(m: &Made, nth: usize, s: &Sheets, read: &ReadPart) -> String {
    let two = m.on == On::Cut && nth == 0;
    let of = match shown(m, s) {
        Of::Window => 0,
        Of::Picture => 1,
        Of::Next if !two => 1,
        Of::Next => 2,
        Of::Stills => 3,
        Of::Words => 4,
        Of::Tones => 5,
    };
    let under = match s.under {
        Under::Next if two => 1,
        Under::Tone => 2,
        _ => 0,
    };
    let show = if two || m.on == On::Space {
        "1.0"
    } else {
        shows(read)
    };
    let mut out = functions(
        read,
        &[
            ("x", "h.n_fx"),
            ("y", "h.n_fy"),
            ("z", "0.0"),
            ("pu", "h.n_u"),
            ("pv", "h.n_v"),
            ("blur", "0.0"),
            ("red", "h.n_red"),
            ("green", "h.n_green"),
            ("blue", "h.n_blue"),
            ("gain", "1.0"),
            ("lift", "0.0"),
            ("tone", "0.0"),
            ("paint", "0.0"),
            ("glow", "0.0"),
            ("show", show),
        ],
    );
    out += &format!("const OF = {of};\nconst UNDER = {under};\n");
    out += &format!("const CELLS = vec2u({}u, {}u);\n", s.cells[0], s.cells[1]);
    out += &flag("WRAP", s.wrap);
    out += &flag("SOFT", read.get("blur").is_some());
    out += &flag("SPACE", m.on == On::Space);
    out + include_str!("sheets.wgsl") + include_str!("ink.wgsl") + include_str!("asks.wgsl")
}
