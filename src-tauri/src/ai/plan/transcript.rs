use crate::ai::context::moments::{collect, Moment, What};
use crate::ai::context::take::Take;
use crate::ai::context::thin;
use crate::ai::llm::budget::tokens;

pub(crate) fn region(x: i32, y: i32, w: u32, h: u32) -> &'static str {
    let col = if x < (w / 3) as i32 {
        0
    } else if x < (2 * w / 3) as i32 {
        1
    } else {
        2
    };
    let row = if y < (h / 3) as i32 {
        0
    } else if y < (2 * h / 3) as i32 {
        1
    } else {
        2
    };
    match (row, col) {
        (0, 0) => "top-left",
        (0, 1) => "top",
        (0, 2) => "top-right",
        (1, 0) => "left",
        (1, 1) => "center",
        (1, 2) => "right",
        _ => match col {
            0 => "bottom-left",
            1 => "bottom",
            _ => "bottom-right",
        },
    }
}

pub(crate) fn fmt(ms: u32) -> String {
    format!("{:.1}", ms as f64 / 1000.0)
}

pub fn frame_lines(times_ms: &[u32]) -> String {
    times_ms
        .iter()
        .enumerate()
        .map(|(i, &t)| format!("\nframe {} at {}s", i + 1, fmt(t)))
        .collect()
}

pub fn serialize(take: &Take, room: u32) -> String {
    let screen = &take.log.screen;
    let head = format!(
        "clip {}s, screen {}x{}",
        fmt(take.dur_ms),
        screen.w,
        screen.h
    );
    let write = |m: &[Moment]| {
        std::iter::once(head.clone())
            .chain(m.iter().map(line))
            .collect::<Vec<_>>()
            .join("\n")
    };
    write(&thin::fit(collect(take), |m| tokens(&write(m)) <= room))
}

fn line(m: &Moment) -> String {
    let span = if m.from == m.to {
        format!("{}s", fmt(m.from))
    } else {
        format!("{}-{}s", fmt(m.from), fmt(m.to))
    };
    let many = |n: u32, word: &str| {
        if n > 1 {
            format!(", {n} {word}")
        } else {
            String::new()
        }
    };
    let what = match &m.what {
        What::Clicks(at) => clicks(at),
        What::Layout(name) => format!("layout -> {name}"),
        What::Typing(n) => format!("typing{}", many(*n, "bursts")),
        What::Quiet(n) => format!("quiet{}", many(*n, "stretches")),
        What::Idle(n) => format!("idle{}", many(*n, "stretches")),
        What::Field => "text field".into(),
        What::Said(text) => format!("says \"{text}\""),
        What::Stir(what) => format!("changes {what}"),
    };
    format!("{span} {what}")
}

fn clicks(at: &[(f32, f32, &'static str)]) -> String {
    if let [(x, y, place)] = at {
        return format!("click ({x:.2},{y:.2}) {place}");
    }
    let count = |p: &str| at.iter().filter(|c| c.2 == p).count();
    let most = at.iter().map(|c| c.2).max_by_key(|p| count(p));
    format!("{} clicks, mostly {}", at.len(), most.unwrap_or("center"))
}

#[cfg(test)]
#[path = "transcript_tests.rs"]
mod tests;
