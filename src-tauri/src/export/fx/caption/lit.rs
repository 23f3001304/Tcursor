use crate::settings::captions::CaptionStyle;

// The contrast that small text needs.
const ENOUGH: f32 = 4.5;
// It goes at most half way to white or black, or it would look like the other words.
const STEPS: u32 = 10;
const WAY: f32 = 0.5;

fn bright(c: [u8; 3]) -> f32 {
    let line = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * line(c[0]) + 0.7152 * line(c[1]) + 0.0722 * line(c[2])
}

fn contrast(a: [u8; 3], b: [u8; 3]) -> f32 {
    let (a, b) = (bright(a), bright(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn blend(a: [u8; 3], b: u8, k: f32) -> [u8; 3] {
    a.map(|v| (v as f32 * (1.0 - k) + b as f32 * k).round() as u8)
}

// The colour of the spoken word. One the user has picked stays as it is; the accent colour gets as much
// lighter or darker as it needs to be read on the box.
pub(super) fn lit(style: &CaptionStyle, accent: [u8; 3]) -> [u8; 3] {
    if let Some(own) = style.highlight_color {
        return own;
    }
    if !style.pill {
        return accent;
    }
    let own = style.pill_color;
    let dark = contrast([255; 3], own) > contrast([0; 3], own);
    // The worst that can lie under a see-through box is what looks like the words on it.
    let to = if dark { 255 } else { 0 };
    let on = blend(own, to, 1.0 - style.pill_alpha as f32 / 100.0);
    (0..=STEPS)
        .map(|i| blend(accent, to, WAY * i as f32 / STEPS as f32))
        .find(|c| contrast(*c, on) >= ENOUGH)
        .unwrap_or(blend(accent, to, WAY))
}

#[cfg(test)]
#[path = "lit_tests.rs"]
mod tests;
