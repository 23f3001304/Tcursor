use crate::ai::context::items::Items;
use crate::ai::context::moments::clip_text;
use crate::ai::context::take::Take;
use crate::ai::llm::budget;
use crate::ai::llm::node::Node;
use crate::ai::llm::prompt::system_prompt;
use crate::ai::plan::offer::Offer;
use crate::ai::plan::schema::{AiAsk, ASK_MAX};
use crate::ai::plan::transcript::{fmt, frame_lines, serialize};

pub struct Brief {
    pub system: String,
    pub user: String,
    pub shape: Node,
    pub window: u32,
}

// INVARIANT: the request is the last thing the model reads. In front of a long recording it is
// forgotten by the time the answer starts.
pub fn brief(take: &Take, items: &Items, ask: Option<&AiAsk>, seen_at: &[u32]) -> Brief {
    let offer = Offer {
        asked: ask.is_some(),
        items,
    };
    let system = system_prompt(&offer, !seen_at.is_empty());
    let mut rest = String::new();
    if !items.is_empty() {
        rest.push_str("\n\nALREADY IN THE EDIT");
        rest.push_str(&items.lines());
    }
    if !seen_at.is_empty() {
        rest.push('\n');
        rest.push_str(&frame_lines(seen_at));
    }
    if let Some(ask) = ask {
        rest.push_str(&request(ask, take.dur_ms, items));
    }
    let room = budget::room(&system, seen_at.len()).saturating_sub(budget::tokens(&rest));
    let user = format!("{}{rest}", serialize(take, room));
    Brief {
        window: budget::window(&system, &user, seen_at.len()),
        shape: offer.schema(),
        system,
        user,
    }
}

fn request(ask: &AiAsk, dur_ms: u32, items: &Items) -> String {
    let picked: Vec<&str> = items.picked().map(|i| i.handle.as_str()).collect();
    let picked = if picked.is_empty() {
        "nothing".to_string()
    } else {
        picked.join(", ")
    };
    format!(
        "\n\nplayhead: {}s\npicked: {picked}\nREQUEST: {}",
        fmt(ask.at_ms.min(dur_ms)),
        clip_text(
            &ask.text.split_whitespace().collect::<Vec<_>>().join(" "),
            ASK_MAX
        )
    )
}

#[cfg(test)]
#[path = "brief_tests.rs"]
mod tests;
