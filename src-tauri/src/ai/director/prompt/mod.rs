pub mod how;

use crate::ai::director::draft::time::say;
use crate::ai::plan::schema::{AiAsk, ASK_MAX};

pub const WRAP_UP: &str =
    "You have nearly used up the time for this video. Correct what is wrong, then call finish.";

// Everything the director knows about directing, for whichever AI is asked to do it.
pub fn guide() -> &'static str {
    concat!(
        include_str!("role.md"),
        "\n",
        include_str!("timeline.md"),
        "\n",
        include_str!("taste.md"),
        "\n",
        include_str!("effects.md"),
        "\n",
        include_str!("recipes.md"),
    )
}

pub fn opening(ask: &AiAsk) -> String {
    let text: String = ask.text.trim().chars().take(ASK_MAX).collect();
    let mut out = format!(
        "The user asks: {text}\n\nThe playhead is at {} s.",
        say(ask.at_ms)
    );
    if !ask.selected.is_empty() {
        let ids: Vec<&str> = ask
            .selected
            .iter()
            .map(|s| s.rsplit(':').next().unwrap_or(s))
            .collect();
        out += &format!(
            " Selected on the timeline: {}. A request about \"this\", or one that does not say what it is about, means that.",
            ids.join(", ")
        );
    }
    out
}

#[cfg(test)]
#[path = "prompt_tests.rs"]
mod tests;
