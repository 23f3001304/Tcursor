use super::*;
use crate::ai::director::tools::TOOLS;
use crate::edit::made::recipes;
use crate::export::looks::catalog::{catalog, entry};

#[test]
fn the_guide_keeps_the_house_rules_itself() {
    let g = guide();
    for bad in ["\u{2014}", "\u{2013}", "AI-powered", "delve", "leverage"] {
        assert!(!g.contains(bad), "{bad}");
    }
    assert!(g.is_ascii(), "no emoji and no fancy quotes");
    assert!(g.len() < 20_000, "{} letters", g.len());
}

#[test]
fn every_tool_is_in_the_guide_by_its_real_name() {
    for t in &TOOLS {
        let known = ["read_edit", "apply"].contains(&t.name) || guide().contains(t.name);
        assert!(known, "{}", t.name);
    }
}

// The names in effects.md are written by hand, so a renamed effect must be noticed here.
#[test]
fn every_effect_it_recommends_exists() {
    let text = include_str!("effects.md");
    let ready = recipes::ready();
    let own = |k: &str| recipes::named(k).is_some() || ready.groups.iter().any(|g| g.key == k);
    let listed = [
        "circle",
        "arrow",
        "highlighter",
        "callout",
        "light",
        "water",
        "jelly",
        "crack",
        "lightning",
        "fireworks",
        "chapters",
        "sunlight",
        "cloth",
        "globe",
        "skyline",
        "vortex",
        "tunnel",
    ];
    for key in listed {
        assert!(entry(key).is_some() && text.contains(key), "{key}");
    }
    for key in ["dive", "swing", "copied"] {
        assert!(own(key) && text.contains(key), "{key}");
    }
    let hyphened = text.split(|c: char| !(c.is_ascii_lowercase() || c == '-'));
    let groups = catalog().groups.iter().map(|g| g.key.as_str());
    let groups: Vec<&str> = groups.collect();
    for word in hyphened.filter(|w| w.contains('-') && w.len() > 3) {
        let known = entry(word).is_some() || groups.contains(&word) || own(word);
        assert!(known, "{word}?");
    }
}

#[test]
fn the_request_comes_with_what_the_user_is_looking_at() {
    let ask = AiAsk {
        text: "  Make this calmer ".into(),
        at_ms: 4_200,
        selected: vec!["zoom:z0".into()],
    };
    let s = opening(&ask);
    assert!(s.starts_with("The user asks: Make this calmer\n"));
    assert!(s.contains("at 4.2 s") && s.contains("timeline: z0."));
}
