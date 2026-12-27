use crate::edit::words::ink::Case;

// A number that counts from one value to another: `{0>128}`, with whatever stands around the numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct Count {
    pub from: f64,
    pub to: f64,
    pub places: usize,
    pub groups: bool,
}

// A stretch of a line that is written in one way.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub text: String,
    pub accent: bool,
    // There is a space in front of it.
    pub gap: bool,
    pub count: Option<Count>,
}

fn number(s: &str) -> Option<(f64, usize, bool)> {
    let s = s.trim();
    let plain = s.replace([',', ' '], "");
    let places = plain.split_once('.').map_or(0, |(_, p)| p.len().min(4));
    let v = plain.parse::<f64>().ok().filter(|v| v.is_finite())?;
    Some((v, places, s.contains(',') || s.contains(' ')))
}

impl Count {
    fn of(inside: &str) -> Option<Count> {
        let (a, b) = inside.split_once('>')?;
        let ((from, p, g), (to, q, h)) = (number(a)?, number(b)?);
        Some(Count {
            from,
            to,
            places: p.max(q),
            groups: g || h,
        })
    }

    pub fn write(&self, v: f64) -> String {
        let plain = format!("{:.*}", self.places, v);
        if !self.groups {
            return plain;
        }
        let (sign, plain) = match plain.strip_prefix('-') {
            Some(rest) => ("-", rest),
            None => ("", plain.as_str()),
        };
        let (whole, rest) = plain.split_at(plain.find('.').unwrap_or(plain.len()));
        let mut out = String::from(sign);
        for (i, c) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i) % 3 == 0 {
                out.push(',');
            }
            out.push(c);
        }
        out + rest
    }

    // The longest it ever gets. Its place in the line is made for that.
    pub fn longest(&self) -> String {
        let (a, b) = (self.write(self.from), self.write(self.to));
        if a.len() > b.len() {
            a
        } else {
            b
        }
    }

    pub fn at(&self, p: f32) -> String {
        self.write(self.from + (self.to - self.from) * p.clamp(0.0, 1.0) as f64)
    }
}

fn cased(text: &str, case: Case) -> String {
    match case {
        Case::Typed => text.to_string(),
        Case::Upper => text.to_uppercase(),
        Case::Lower => text.to_lowercase(),
    }
}

#[derive(Default)]
struct Line {
    runs: Vec<Run>,
    text: String,
    gap: bool,
    accent: bool,
}

impl Line {
    fn end_run(&mut self, next_gap: bool) {
        let text = std::mem::take(&mut self.text);
        let whole = text.trim_end();
        let trailing = whole.len() < text.len();
        if !whole.is_empty() {
            self.runs.push(Run {
                text: whole.to_string(),
                accent: self.accent,
                gap: self.gap,
                count: None,
            });
            self.gap = false;
        }
        self.gap |= trailing || next_gap;
    }
}

// The words as they are typed, line by line: words in *stars* are the accent, {0>128} counts. A star or a
// brace that has no partner is an ordinary sign.
pub fn read(text: &str, case: Case) -> Vec<Vec<Run>> {
    let mut lines = Vec::new();
    for raw in text.lines() {
        let raw = cased(raw, case);
        let mut line = Line::default();
        let mut rest = raw.trim();
        let mut stars = rest.matches('*').count();
        while let Some(c) = rest.chars().next() {
            let tail = &rest[c.len_utf8()..];
            if c == '*' && (line.accent || stars > 1) {
                stars -= 1;
                line.end_run(false);
                line.accent = !line.accent;
                rest = tail;
                continue;
            }
            let inside = tail.split_once('}').filter(|_| c == '{');
            if let Some((count, after)) = inside.and_then(|(i, a)| Some((Count::of(i)?, a))) {
                line.end_run(false);
                line.runs.push(Run {
                    text: count.longest(),
                    accent: line.accent,
                    gap: std::mem::take(&mut line.gap),
                    count: Some(count),
                });
                rest = after;
                continue;
            }
            if c.is_whitespace() && line.text.is_empty() {
                line.gap = !line.runs.is_empty();
            } else {
                line.text.push(c);
            }
            rest = tail;
        }
        line.end_run(false);
        lines.push(line.runs);
    }
    while lines.last().is_some_and(Vec::is_empty) {
        lines.pop();
    }
    let first = lines.iter().position(|l| !l.is_empty());
    lines.split_off(first.unwrap_or(lines.len()))
}

#[cfg(test)]
#[path = "said_tests.rs"]
mod tests;
