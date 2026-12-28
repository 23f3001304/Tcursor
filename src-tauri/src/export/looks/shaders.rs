use crate::export::looks::ink::pen::own::Own;
use crate::export::looks::made::{GLASS, MADE};
use std::collections::HashMap;
use std::sync::OnceLock;

pub const COMMON: &str = include_str!("shaders/common.wgsl");
pub const SCENE: &str = include_str!("shaders/scene.wgsl");
pub const ONTO: &str = include_str!("shaders/onto.wgsl");
pub const ONLY: &str = include_str!("shaders/only.wgsl");
pub const SEA: &str = include_str!("shaders/sea.wgsl");
pub const COPY: &str = include_str!("shaders/copy.wgsl");
pub const DOWN: &str = include_str!("shaders/down.wgsl");
const INK: &str = include_str!("shaders/ink.wgsl");
const INK_PLAIN: &str = include_str!("shaders/ink-plain.wgsl");
const AIR_PLAIN: &str = include_str!("shaders/air-plain.wgsl");
const LIB: &str = include_str!("shaders/lib.wgsl");
const PARTS: &str = include_str!("shaders/parts.wgsl");
const MESH: &str = include_str!("shaders/mesh.wgsl");
const DABS: &str = include_str!("shaders/sprites.wgsl");

const FX: [&str; 9] = [
    include_str!("shaders/fx-first.wgsl"),
    include_str!("shaders/fx-clicks.wgsl"),
    include_str!("shaders/fx-clicks2.wgsl"),
    include_str!("shaders/fx-moves.wgsl"),
    include_str!("shaders/fx-moves2.wgsl"),
    include_str!("shaders/fx-point.wgsl"),
    include_str!("shaders/fx-light2.wgsl"),
    include_str!("shaders/fx-business.wgsl"),
    include_str!("shaders/fx-text.wgsl"),
];
const SHAPES: [&str; 3] = [
    include_str!("shaders/mesh-depth.wgsl"),
    include_str!("shaders/mesh-depth2.wgsl"),
    include_str!("shaders/mesh-moves.wgsl"),
];
const SPRITES: [&str; 1] = [include_str!("shaders/sprite-list.wgsl")];

type Sections = HashMap<&'static str, &'static str>;

// A file holds many looks, each under a line `//# name`.
fn sections(files: &[&'static str]) -> Sections {
    let parts = files.iter().flat_map(|f| f.split("//# ").skip(1));
    parts
        .filter_map(|p| p.split_once('\n'))
        .map(|(name, body)| (name.trim(), body))
        .collect()
}

fn fx() -> &'static Sections {
    static S: OnceLock<Sections> = OnceLock::new();
    S.get_or_init(|| sections(&FX))
}

fn shapes() -> &'static Sections {
    static S: OnceLock<Sections> = OnceLock::new();
    S.get_or_init(|| sections(&SHAPES))
}

fn sprites() -> &'static Sections {
    static S: OnceLock<Sections> = OnceLock::new();
    S.get_or_init(|| sections(&SPRITES))
}

// The pass whose text may bring formulas of its own.
const OWN_FX: &str = "text";

// What a written effect is until its own code is there: the picture as it is.
const FX_NONE: &str = "fn fx(px: vec2f, s: f32) -> vec3f { return S(px, 0.0); }\n";
const MESH_NONE: &str = "fn vert(v: u32, i: u32) -> V { return made(vec3f(0.0), vec3f(0.0, 0.0, -1.0), vec2f(0.0), vec4f(0.0)); }\nfn paint(v: V, px: vec2f) -> vec4f { return vec4f(0.0); }\nfn under(px: vec2f) -> vec3f { return S(px, 0.0); }\n";

pub fn fx_source(name: &str, own: Option<&Own>) -> Option<String> {
    if name == MADE {
        let code = own.and_then(|o| o.fx.as_deref()).unwrap_or(FX_NONE);
        return Some(format!("{COMMON}{LIB}{code}"));
    }
    let air = match name == OWN_FX {
        true => own.and_then(|o| o.fx.as_deref()).unwrap_or(AIR_PLAIN),
        false => "",
    };
    Some(format!("{COMMON}{LIB}{PARTS}{}{air}", fx().get(name)?))
}

// The words, with the texture of one text in the place of the plain one.
pub fn ink_source(own: Option<&Own>) -> String {
    let own = own.and_then(|o| o.ink.as_deref()).unwrap_or(INK_PLAIN);
    format!("{COMMON}{INK}{own}")
}

pub fn mesh_source(name: &str, own: Option<&Own>) -> Option<String> {
    if [MADE, GLASS].contains(&name) {
        let code = own.and_then(|o| o.fx.as_deref()).unwrap_or(MESH_NONE);
        return Some(format!("{COMMON}{MESH}{code}"));
    }
    Some(format!("{COMMON}{MESH}{}", shapes().get(name)?))
}

pub fn dabs_source(name: &str) -> Option<String> {
    Some(format!("{COMMON}{DABS}{}", sprites().get(name)?))
}

// Whether a pass looks at the window itself, not only at the picture so far.
pub fn reads_window(name: &str) -> bool {
    let uses = |body: &&str| {
        ["app(", "apps,", "scene(", "card("]
            .iter()
            .any(|f| body.contains(f))
    };
    fx().get(name).is_some_and(uses)
}

#[cfg(test)]
#[path = "shaders_tests.rs"]
pub(crate) mod tests;
