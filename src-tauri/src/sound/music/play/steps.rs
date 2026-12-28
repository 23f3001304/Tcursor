// What stands at one sixteenth of a bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub at: usize,
    // How many sixteenths it is held.
    pub held: usize,
    pub sign: char,
    pub loud: f32,
}

// Reads a line such as "9--.5...7.5.": a figure from 1 to 9 is how loud, "-" holds what was there, a letter
// means something to whoever plays it. A line of 32 is two bars, and `bar` says which one is wanted.
pub fn read(line: &str, bar: usize) -> Vec<Step> {
    let signs: Vec<char> = line.chars().filter(|c| !c.is_whitespace()).collect();
    if signs.len() < 16 {
        return Vec::new();
    }
    let of = signs.len() / 16;
    let from = bar % of * 16;
    let mine = &signs[from..from + 16];
    let mut out = Vec::new();
    for (at, &sign) in mine.iter().enumerate() {
        if sign == '.' || sign == '-' {
            continue;
        }
        let held = 1 + mine[at + 1..].iter().take_while(|s| **s == '-').count();
        let loud = sign.to_digit(10).map_or(0.75, |d| d as f32 / 9.0);
        out.push(Step {
            at,
            held,
            sign,
            loud,
        });
    }
    out
}

// Where a sixteenth falls, in beats. With swing every second one comes later.
pub fn beat_of(step: usize, swing: f32) -> f32 {
    step as f32 / 4.0 + if step % 2 == 1 { swing * 0.25 } else { 0.0 }
}
