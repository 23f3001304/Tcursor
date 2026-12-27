pub mod clicks;
pub mod cuts;
pub mod depth;
pub mod gear;
pub mod light;
pub mod made;
pub mod point;

use gear::Gear;
use std::collections::HashMap;
use std::sync::OnceLock;

// INVARIANT: every look of the catalogue has a gear, and no gear is without a look. A test holds it.
pub fn gear(key: &str) -> Option<&'static Gear> {
    static BY_KEY: OnceLock<HashMap<&'static str, &'static Gear>> = OnceLock::new();
    let all = || {
        [
            depth::LOOKS,
            clicks::LOOKS,
            cuts::LOOKS,
            light::LOOKS,
            made::LOOKS,
            point::LOOKS,
            super::ink::LOOKS,
        ]
        .into_iter()
        .flatten()
    };
    BY_KEY
        .get_or_init(|| all().map(|g| (g.key, g)).collect())
        .get(key)
        .copied()
}

#[cfg(test)]
#[path = "story_tests.rs"]
mod tests;
