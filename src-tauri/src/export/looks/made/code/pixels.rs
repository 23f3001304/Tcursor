use super::{flag, functions, shows};
use crate::edit::made::check::ReadPart;
use crate::edit::made::parts::{for_words, Beyond, Pixels};
use crate::edit::made::{Made, On};

pub fn pixels(m: &Made, nth: usize, p: &Pixels, read: &ReadPart) -> String {
    // Only the first part has both clips: after it there is one picture again.
    let two = m.on == On::Cut && nth == 0;
    let has = |keys: &[&str]| keys.iter().any(|k| read.get(k).is_some());
    let beyond = match p.beyond {
        Beyond::Stretch => 0,
        Beyond::Mirror => 1,
        Beyond::Repeat => 2,
        Beyond::Nothing => 3,
    };
    let show = if two || p.words { "1.0" } else { shows(read) };
    // Words are seen as far as there is ink. A formula that asks for the ink says itself where they are.
    let asks = !p.show.trim().is_empty() && (for_words(&p.show) || for_words(&p.with));
    let own_ink = p.words && (asks || read.shown_by_ink());
    let mut out = functions(
        read,
        &[
            ("x", "h.n_x"),
            ("y", "h.n_y"),
            ("x2", "m_x(h)"),
            ("y2", "m_y(h)"),
            ("next", if two { "step(0.5, every(4))" } else { "0.0" }),
            ("smear_x", "0.0"),
            ("smear_y", "0.0"),
            ("split_x", "0.0"),
            ("split_y", "0.0"),
            ("blur", "0.0"),
            ("high", "0.0"),
            ("bend", "0.0"),
            ("shine", "0.0"),
            ("ago", "0.0"),
            ("still", "0.0"),
            ("daub", "0.0"),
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
    out += &format!("const BEYOND = {beyond};\n");
    out += &flag("TWO", two);
    out += &flag("WORDS", p.words);
    out += &flag("OWN_INK", own_ink);
    out += &flag("SPLIT", has(&["split_x", "split_y"]));
    out += &flag(
        "SOFT",
        has(&["smear_x", "smear_y", "blur", "split_x", "split_y"]),
    );
    out += &flag("HIGH", has(&["high"]));
    out += &flag("AGO", has(&["ago"]) && !p.words);
    out += &flag("STILL", has(&["still"]));
    out += &flag("DAUB", has(&["daub"]) && !two && !p.words);
    out += &flag("CLEAN", has(&["clean"]));
    // The first part sees the picture as it is, and a change-over then has the coming clip there.
    out += &flag("WAS", nth > 0);
    let words = match m.word {
        Some(_) => include_str!("letters.wgsl"),
        None => include_str!("words.wgsl"),
    };
    let asks = include_str!("asks.wgsl");
    out + include_str!("pixels.wgsl") + words + include_str!("ink.wgsl") + asks
}
