use crate::edit::words::own::{Stuff, STUFF};
use crate::export::looks::core::formula::{help, known};

const SHADER: &str = include_str!("../../../shaders/ink-own.wgsl");
const CALL: &str = "(m.x, m.y, m.u, m.v, m.e, m.t, m.i, m.r, m.p)";

// The formulas of one texture as functions, and what the parts of the shader call for it.
struct Made {
    functions: String,
    say: String,
    high: String,
    has: String,
    look: String,
    size: String,
}

fn made(n: usize, s: &Stuff) -> Made {
    let mut functions = String::new();
    let mut call = |(key, text): (&str, &str)| {
        let f = known(text, &STUFF)?;
        let name = format!("own{n}_{key}");
        functions += &f.wgsl(&name, &STUFF);
        Some(format!("{name}{CALL}"))
    };
    let [tone, red, green, blue, light, high, cover] = s.formulas().map(&mut call);
    let has = |v: &Option<String>| v.is_some();
    let or = |v: Option<String>, usual: &str| v.unwrap_or(usual.to_string());
    let rgb = has(&red) || has(&green) || has(&blue);
    let look = [s.bevel, s.gloss, s.metal, high.is_some() as u8 as f32];
    Made {
        has: format!("vec2<bool>({}, {rgb})", has(&tone)),
        look: format!(
            "vec4f({:?}, {:?}, {:?}, {:?})",
            look[0], look[1], look[2], look[3]
        ),
        size: format!("vec2f({:?}, {:?})", s.scale.max(0.01), s.speed),
        say: format!(
            "Say({}, {}, {}, vec3f({}, {}, {}))",
            or(tone, "0.0"),
            or(light, "0.0"),
            or(cover, "1.0"),
            or(red, "0.0"),
            or(green, "0.0"),
            or(blue, "0.0"),
        ),
        high: or(high, "0.0"),
        functions,
    }
}

// The end of `ink.wgsl` for the two textures of a text: that of its words, and that of its accent.
pub fn code(both: [&Stuff; 2]) -> Option<String> {
    if both.iter().all(|s| s.plain()) {
        return None;
    }
    let [a, b] = [made(1, both[0]), made(2, both[1])];
    let pick = |head: &str, kind: &str, a: &str, b: &str| {
        format!("fn {head} -> {kind} {{ if (n == 2) {{ return {b}; }} return {a}; }}\n")
    };
    let parts = [
        help(),
        a.functions,
        b.functions,
        pick("own_say(n: i32, m: Mine)", "Say", &a.say, &b.say),
        pick("own_high(n: i32, m: Mine)", "f32", &a.high, &b.high),
        pick("own_has(n: i32)", "vec2<bool>", &a.has, &b.has),
        pick("own_look(n: i32)", "vec4f", &a.look, &b.look),
        pick("own_size(n: i32)", "vec2f", &a.size, &b.size),
        SHADER.to_string(),
    ];
    Some(parts.concat())
}
