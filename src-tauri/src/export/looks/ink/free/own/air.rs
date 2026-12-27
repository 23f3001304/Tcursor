use crate::edit::words::own::{AIR, WARP};
use crate::edit::words::Words;
use crate::export::looks::core::formula::{help, known};
use crate::export::looks::ink::free::draw::tint::tones;
use crate::export::looks::ink::pen::paint::Rgb;

const PLACE: &str = "m.x, m.y, m.u, m.v, m.t, m.left, m.len, m.p, m.mx, m.my, m.cx, m.cy, m.click";

fn colour(c: Rgb) -> String {
    format!("vec3f({:?}, {:?}, {:?})", c[0], c[1], c[2])
}

// How the text bends and what is in the air around it, as the end of the pass `text`.
pub fn code(w: &Words) -> Option<String> {
    let warp = [&w.warp.x, &w.warp.y].map(|f| known(f, &WARP));
    let [tone, much] = [&w.air.tone, &w.air.much].map(|f| known(f, &AIR));
    if warp.iter().all(|f| f.is_none()) && much.is_none() {
        return None;
    }
    let mut out = help();
    let mut push = Vec::new();
    for (f, name) in warp.iter().zip(["own_x", "own_y"]) {
        push.push(match f {
            Some(f) => {
                out += &f.wgsl(name, &WARP);
                format!("{name}({PLACE})")
            }
            None => "0.0".to_string(),
        });
    }
    out += &format!(
        "fn own_warp(m: Air) -> vec2f {{ return vec2f({}); }}\n",
        push.join(", ")
    );
    let near = AIR.iter().position(|n| *n == "near").unwrap_or(0);
    let uses = [&tone, &much]
        .iter()
        .any(|f| f.as_ref().is_some_and(|f| f.uses(near)));
    let mut body = "return vec4f(0.0);".to_string();
    if let Some(much) = much {
        out += &much.wgsl("own_much", &AIR);
        let all = tones(if w.air.tones.is_empty() {
            &w.ink.tones
        } else {
            &w.air.tones
        });
        let call = |name: &str| format!("{name}({PLACE}, m.on, m.near)");
        let at = match tone {
            Some(f) => {
                out += &f.wgsl("own_tone", &AIR);
                call("own_tone")
            }
            None => "m.near".to_string(),
        };
        body = format!(
            "let much = clamp({}, 0.0, 1.0); let t = clamp({at}, 0.0, 1.0) * {:?}; var c = {};",
            call("own_much"),
            (all.len() - 1).max(1) as f32,
            colour(all[0]),
        );
        for (i, c) in all.iter().enumerate().skip(1) {
            let c = colour(*c);
            body += &format!(
                " c = mix(c, {c}, clamp(t - {:?}, 0.0, 1.0));",
                (i - 1) as f32
            );
        }
        body += " return vec4f(c * much, much);";
    }
    out += &format!("fn own_air(m: Air) -> vec4f {{ {body} }}\n");
    out += &format!(
        "const OWN_FRONT = {}; const OWN_NEAR = {uses}; const OWN_LIGHT = {};\n",
        w.air.front, w.air.light
    );
    Some(out)
}
