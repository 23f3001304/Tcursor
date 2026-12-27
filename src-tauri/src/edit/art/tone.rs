use super::ready::styles::{style, FIRST};
use super::Art;
use crate::export::looks::core::opts::rgb;

// What a colour of a drawing says: how red, green and blue it is, and how much of it there is.
pub type Tone = ([f32; 3], f32);

fn short(hex: &str) -> Option<String> {
    let h = hex
        .strip_prefix('#')
        .filter(|h| h.len() == 3 && h.is_ascii())?;
    let twice = h.chars().flat_map(|c| [c, c]);
    Some(std::iter::once('#').chain(twice).collect())
}

fn plain(hex: &str) -> Option<[f32; 3]> {
    rgb(hex).or_else(|| rgb(&short(hex)?))
}

impl Art {
    // A colour by its name in this drawing, in its style, or as #rrggbb. "accent/0.4" is less of it, and
    // "accent>ink/0.3" is on its way from one to the other.
    pub fn tone(&self, said: &str) -> Option<Tone> {
        let (name, rest) = said.trim().split_once('/').unwrap_or((said.trim(), "1"));
        let much: f32 = rest.trim().parse().ok().filter(|v: &f32| v.is_finite())?;
        if let Some((a, b)) = name.split_once('>') {
            let (a, b) = (self.named(a.trim())?, self.named(b.trim())?);
            let mixed = [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * much.clamp(0.0, 1.0));
            return Some((mixed, 1.0));
        }
        Some((self.named(name.trim())?, much.clamp(0.0, 1.0)))
    }

    fn named(&self, name: &str) -> Option<[f32; 3]> {
        if name.starts_with('#') {
            return plain(name);
        }
        let own = self.tones.get(name).filter(|t| t.starts_with('#'));
        let dressed = || style(&self.style).unwrap_or(style(FIRST)?).tones.get(name);
        plain(own.or_else(dressed)?)
    }
}
