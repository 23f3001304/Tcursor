// A number as somebody typed it, in parts: what stands before and after it, its value, how many digits
// follow the point, and the signs that part thousands and digits.
#[derive(Clone, Debug, PartialEq)]
pub struct Figure<'a> {
    pub before: &'a str,
    pub after: &'a str,
    typed: &'a str,
    pub value: f64,
    digits: usize,
    point: char,
    comma: Option<char>,
}

fn apart(c: char) -> bool {
    matches!(c, '.' | ',' | ' ' | '\u{a0}' | '\u{202f}' | '\'')
}

impl Figure<'_> {
    pub fn read(text: &str) -> Option<Figure<'_>> {
        let from = text.find(|c: char| c.is_ascii_digit())?;
        let mut to = from;
        for (i, c) in text[from..].char_indices() {
            let next = text[from + i + c.len_utf8()..].starts_with(|c: char| c.is_ascii_digit());
            if c.is_ascii_digit() {
                to = from + i + 1;
            } else if !(apart(c) && next) {
                break;
            }
        }
        let typed = &text[from..to];
        let signs: Vec<(usize, char)> = typed.char_indices().filter(|(_, c)| apart(*c)).collect();
        let last = signs.last().copied();
        // The last sign is the point, unless it parts thousands: more than one of it, or a comma or a
        // space before exactly three digits.
        let point = last.filter(|&(i, c)| {
            let three = typed.len() - i - c.len_utf8() == 3;
            let many = signs.iter().filter(|s| s.1 == c).count() > 1;
            matches!(c, '.' | ',') && !many && !(three && c == ',')
        });
        let comma = signs.iter().find(|s| Some(**s) != point).map(|s| s.1);
        let whole = &typed[..point.map_or(typed.len(), |p| p.0)];
        let part = point.map_or("", |p| &typed[p.0 + 1..]);
        let digits: String = whole.chars().filter(char::is_ascii_digit).collect();
        Some(Figure {
            before: &text[..from],
            after: &text[to..],
            typed,
            value: format!("{digits}.{part}0").parse().unwrap_or(0.0),
            digits: part.len(),
            point: point.map_or('.', |p| p.1),
            comma,
        })
    }

    // The number at `run` (0 to 1) of its way up from zero, written the way it was typed.
    pub fn at(&self, run: f32) -> String {
        if run >= 1.0 {
            return self.typed.to_string();
        }
        let text = format!(
            "{:.*}",
            self.digits.min(9),
            self.value * run.max(0.0) as f64
        );
        let (whole, part) = text.split_once('.').unwrap_or((&text, ""));
        let mut out = String::new();
        for (i, c) in whole.chars().enumerate() {
            if let Some(comma) = self.comma.filter(|_| i > 0 && (whole.len() - i) % 3 == 0) {
                out.push(comma);
            }
            out.push(c);
        }
        if !part.is_empty() {
            out.push(self.point);
            out.push_str(part);
        }
        out
    }
}

#[cfg(test)]
#[path = "figure_tests.rs"]
mod tests;
