// What the director looks up only when it writes something of its own, so that nobody pays for it otherwise.
pub const TOPICS: [&str; 12] = [
    "text", "movement", "marks", "texture", "effects", "graphics", "charts", "drawing", "space",
    "scenes", "formulas", "demos",
];

pub fn part(about: &str) -> Option<&'static str> {
    Some(match about {
        "text" => include_str!("text.md"),
        "movement" => include_str!("movement.md"),
        "marks" => include_str!("marks.md"),
        "texture" => include_str!("texture.md"),
        "effects" => include_str!("effects.md"),
        "graphics" => include_str!("graphics.md"),
        "charts" => include_str!("charts.md"),
        "drawing" => include_str!("drawing.md"),
        "space" => include_str!("space.md"),
        "scenes" => include_str!("scenes.md"),
        "formulas" => include_str!("formulas.md"),
        "demos" => include_str!("demos.md"),
        _ => return None,
    })
}

#[cfg(test)]
#[path = "how_tests.rs"]
mod tests;
