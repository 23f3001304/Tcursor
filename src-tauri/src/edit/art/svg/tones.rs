use crate::edit::art::shape::{after, Matrix, SAME};

// The colours that have a name in CSS.
fn named(name: &str) -> Option<String> {
    let mut words = include_str!("names.txt").split_whitespace();
    while let (Some(n), Some(hex)) = (words.next(), words.next()) {
        if n == name {
            return Some(format!("#{hex}"));
        }
    }
    None
}

// A length with its unit. Everything else than a plain number or pixels is only roughly right.
pub fn length(s: &str) -> Option<f32> {
    let s = s.trim();
    let end = s.find(|c: char| !(c.is_ascii_digit() || "+-.eE".contains(c)));
    let end = end.unwrap_or(s.len());
    // "2em" ends in a letter that could belong to the number.
    let (number, unit) = match s[..end].parse::<f32>() {
        Ok(v) => (v, &s[end..]),
        Err(_) => {
            let end = s.find(|c: char| c.is_ascii_alphabetic() || c == '%')?;
            (s[..end].parse().ok()?, &s[end..])
        }
    };
    let k = match unit.trim() {
        "pt" => 4.0 / 3.0,
        "mm" => 3.7795,
        "cm" => 37.795,
        "in" => 96.0,
        "em" | "rem" => 16.0,
        "%" => return None,
        _ => 1.0,
    };
    Some(number * k).filter(|v| v.is_finite())
}

fn numbers(s: &str) -> Vec<f32> {
    s.split(|c: char| c == ',' || c == ' ' || c == '\n' || c == '\t')
        .filter_map(|v| length(v).or_else(|| v.strip_suffix('%')?.parse().ok()))
        .collect()
}

// A colour as #rrggbb with how much of it there is. "none" is none of it.
pub fn colour(s: &str) -> Option<(String, f32)> {
    let s = s.trim();
    let low = s.to_ascii_lowercase();
    let hex = |s: &str| {
        s.chars()
            .skip(1)
            .all(|c| c.is_ascii_hexdigit())
            .then(|| s.to_string())
    };
    match low.as_str() {
        "none" | "transparent" => return Some((String::new(), 0.0)),
        "currentcolor" => return Some(("ink".into(), 1.0)),
        _ => {}
    }
    if low.starts_with('#') {
        let low = hex(&low)?;
        let of = |s: &str| u8::from_str_radix(s, 16).ok();
        return match low.len() {
            4 | 7 => Some((low, 1.0)),
            5 => Some((low[..4].into(), of(&low[4..])? as f32 / 15.0)),
            9 => Some((low[..7].into(), of(&low[7..])? as f32 / 255.0)),
            _ => None,
        };
    }
    if let Some(inside) = low.strip_prefix("rgb").and_then(|r| r.split_once('(')) {
        let inside = inside.1.trim_end_matches(')').replace('/', " ");
        // Each of them may be written as a part of a hundred.
        let read = |s: &str, all: f32| match s.strip_suffix('%') {
            Some(v) => v.parse::<f32>().ok().map(|v| v / 100.0 * all),
            None => s.parse().ok(),
        };
        let v: Vec<&str> = inside
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|s| !s.is_empty())
            .collect();
        let tone = |i: usize| Some(read(v.get(i)?, 255.0)?.round().clamp(0.0, 255.0) as u8);
        let (r, g, b) = (tone(0)?, tone(1)?, tone(2)?);
        let alpha = v.get(3).and_then(|s| read(s, 1.0)).unwrap_or(1.0);
        return Some((format!("#{r:02x}{g:02x}{b:02x}"), alpha.clamp(0.0, 1.0)));
    }
    named(&low).map(|h| (h, 1.0))
}

// The moves of a `transform`, the first one done last.
pub fn moves(s: &str) -> Matrix {
    let mut all = SAME;
    for part in s.split(')') {
        let Some((name, inside)) = part.split_once('(') else {
            continue;
        };
        let v = numbers(inside);
        let at = |i: usize, or: f32| v.get(i).copied().unwrap_or(or);
        let name = name.trim_matches(|c: char| !c.is_ascii_alphabetic());
        let one = match name {
            "matrix" if v.len() == 6 => [v[0], v[1], v[2], v[3], v[4], v[5]],
            "translate" => [1.0, 0.0, 0.0, 1.0, at(0, 0.0), at(1, 0.0)],
            "scale" => [at(0, 1.0), 0.0, 0.0, at(1, at(0, 1.0)), 0.0, 0.0],
            "rotate" => {
                let (s, c) = at(0, 0.0).to_radians().sin_cos();
                let (x, y) = (at(1, 0.0), at(2, 0.0));
                [c, s, -s, c, x - c * x + s * y, y - s * x - c * y]
            }
            "skewX" => [1.0, 0.0, at(0, 0.0).to_radians().tan(), 1.0, 0.0, 0.0],
            "skewY" => [1.0, at(0, 0.0).to_radians().tan(), 0.0, 1.0, 0.0, 0.0],
            _ => SAME,
        };
        all = after(&all, &one);
    }
    all
}

pub fn pairs(s: &str) -> Vec<[f32; 2]> {
    // "1-2" is two numbers.
    let mut apart = String::with_capacity(s.len() + 16);
    let mut was = ' ';
    for c in s.chars() {
        if c == '-' && was != 'e' && was != 'E' {
            apart.push(' ');
        }
        apart.push(c);
        was = c;
    }
    let v = numbers(&apart);
    v.chunks_exact(2).map(|p| [p[0], p[1]]).collect()
}

pub fn box_of(s: &str) -> Option<[f32; 4]> {
    let v = numbers(s);
    (v.len() == 4 && v[2] > 0.0 && v[3] > 0.0).then(|| [v[0], v[1], v[2], v[3]])
}
