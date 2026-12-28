// What the director looks up only when it writes something of its own, so that nobody pays for it otherwise.
pub const TOPICS: [&str; 25] = [
    "films",
    "craft",
    "explainers",
    "essays",
    "voice",
    "shots",
    "text",
    "movement",
    "marks",
    "texture",
    "effects",
    "styles",
    "cuts",
    "graphics",
    "charts",
    "drawing",
    "letters",
    "mixing",
    "space",
    "world",
    "scenes",
    "sound",
    "formulas",
    "assets",
    "demos",
];

pub fn part(about: &str) -> Option<&'static str> {
    Some(match about {
        "films" => include_str!("films.md"),
        "craft" => include_str!("craft.md"),
        "explainers" => include_str!("explainers.md"),
        "essays" => include_str!("essays.md"),
        "voice" => include_str!("voice.md"),
        "shots" => include_str!("shots.md"),
        "text" => include_str!("text.md"),
        "movement" => include_str!("movement.md"),
        "marks" => include_str!("marks.md"),
        "texture" => include_str!("texture.md"),
        "effects" => include_str!("effects.md"),
        "styles" => include_str!("styles.md"),
        "cuts" => include_str!("cuts.md"),
        "graphics" => include_str!("graphics.md"),
        "charts" => include_str!("charts.md"),
        "drawing" => include_str!("drawing.md"),
        "letters" => include_str!("letters.md"),
        "mixing" => include_str!("mixing.md"),
        "space" => include_str!("space.md"),
        "world" => include_str!("world.md"),
        "scenes" => include_str!("scenes.md"),
        "sound" => include_str!("sound.md"),
        "formulas" => include_str!("formulas.md"),
        "assets" => include_str!("assets.md"),
        "demos" => include_str!("demos.md"),
        _ => return None,
    })
}

#[cfg(test)]
#[path = "how_tests.rs"]
mod tests;
