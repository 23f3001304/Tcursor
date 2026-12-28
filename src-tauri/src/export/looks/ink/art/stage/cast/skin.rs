use super::super::super::draw::picked;
use super::super::super::live::Live;
use crate::edit::art::part::kinds::{Fill, Kind, Shades};
use crate::edit::art::part::stage::Stuff;
use crate::edit::art::part::Part;
use crate::export::looks::solid::{Grain, Skin};

// What each stuff does with light.
pub fn stuff(s: Stuff, mut k: Skin) -> Skin {
    (k.rough, k.metal, k.coat) = match s {
        Stuff::Matte => (0.6, 0.0, 0.0),
        Stuff::Glossy => (0.32, 0.0, 0.9),
        Stuff::Metal => (0.24, 1.0, 0.0),
        Stuff::Glass => (0.08, 0.0, 1.0),
        Stuff::Glow => (0.5, 0.0, 0.0),
        Stuff::Clay => (0.95, 0.0, 0.0),
        Stuff::Screen => (0.3, 0.0, 0.8),
        Stuff::Paper => (0.92, 0.0, 0.0),
        Stuff::Rubber => (0.52, 0.0, 0.0),
        Stuff::Satin => (0.36, 0.0, 0.0),
        Stuff::Lacquer => (0.4, 0.0, 1.0),
        Stuff::Stone => (0.72, 0.0, 0.0),
        Stuff::Brushed => (0.36, 1.0, 0.0),
    };
    match s {
        Stuff::Glass => k.alpha *= 0.38,
        Stuff::Glow => k.glow = k.glow.max(1.5),
        Stuff::Screen => k.glow = k.glow.max(0.86),
        Stuff::Paper => k.grain = Grain::Paper,
        Stuff::Stone => k.grain = Grain::Stone,
        Stuff::Brushed => k.grain = Grain::Brushed,
        _ => {}
    }
    k
}

pub fn tone(l: &Live, fill: Option<&Fill>, usual: &str) -> ([f32; 3], f32) {
    if let Some(Fill::Many(Shades {
        tones,
        at: Some(at),
        ..
    })) = fill
    {
        let all: Vec<_> = tones.iter().filter_map(|c| l.tone(c)).collect();
        return picked(&all, l.num(at));
    }
    let first = match fill {
        Some(Fill::One(c)) => c.as_str(),
        Some(Fill::Many(s)) => s.tones.first().map_or(usual, String::as_str),
        None => usual,
    };
    l.tone(first).unwrap_or(([0.5; 3], 1.0))
}

pub fn skin(p: &Part, l: &Live) -> Skin {
    let usual = match (p.kind, p.line.as_str()) {
        (Kind::Words | Kind::Icon, _) => "ink",
        (_, "") => "accent",
        (_, line) => line,
    };
    let (tone, alpha) = tone(l, p.fill.as_ref(), usual);
    let own = Skin {
        tone,
        alpha,
        glow: p.glow * 1.5,
        ..Skin::default()
    };
    stuff(p.solid.stuff.unwrap_or(Stuff::Matte), own)
}
