pub mod turn;

use crate::platform;
use serde::Serialize;
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

// The memory of the graphics card in MiB: all of it, and what every program together has left.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    pub all: u32,
    pub free: u32,
}

// What something takes of it, in MiB. With less than `least` it does not work, and more than `most` is no use to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Need {
    pub least: u32,
    pub most: u32,
}

// How something is to be worked out now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    // On the card, with no more than so many MiB of it.
    Card(u32),
    // On the card, and nobody knows what is free: the program has to find out by itself.
    Unknown,
    // There is no room for it on the card.
    Full(Card),
}

// Where the card with the most memory comes in the list of Vulkan, if there is more than one.
pub fn nth() -> Option<usize> {
    static NTH: OnceLock<Option<usize>> = OnceLock::new();
    *NTH.get_or_init(|| {
        let id = platform::card_id()?;
        let vulkan = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN,
            ..Default::default()
        });
        let all = vulkan.enumerate_adapters(wgpu::Backends::VULKAN);
        let own = |a: &wgpu::Adapter| [a.get_info().vendor, a.get_info().device] == id;
        all.iter().position(own).filter(|_| all.len() > 1)
    })
}

// INVARIANT: every program with a model is told which card to use. Left alone some of them take the one inside the
// processor, because that one counts the memory of the computer as its own, and are a hundred times slower.
pub fn only(c: &mut Command) {
    if let Some(n) = nth() {
        c.env("GGML_VK_VISIBLE_DEVICES", n.to_string());
    }
}

// A program that has just ended gives its memory back a moment later.
const AGAIN: u32 = 8;
const MOMENT: Duration = Duration::from_millis(250);

impl Card {
    pub fn now() -> Option<Self> {
        // Tests must come out the same whatever else runs on this computer.
        #[cfg(test)]
        if std::env::var_os(crate::settings::store::BENCH).is_none() {
            return None;
        }
        platform::card()
    }

    // INVARIANT: this much stays free whatever is made, for the desktop, for a recording that may begin and for
    // the other programs of the person.
    pub fn kept(&self) -> u32 {
        (self.all / 6).clamp(512, 2560)
    }

    pub fn room(&self) -> u32 {
        self.free.saturating_sub(self.kept())
    }

    pub fn way(self, need: Need) -> Way {
        match self.room() {
            r if r >= need.least => Way::Card(r.min(need.most)),
            _ => Way::Full(self),
        }
    }

    // "1.2 of 16 GB"
    pub fn said(&self) -> String {
        let gb = |v: u32| (v as f32 / 1024.0 * 10.0).round() / 10.0;
        format!("{} of {} GB", gb(self.free), gb(self.all))
    }
}

pub fn at_once(need: Need) -> Way {
    Card::now().map_or(Way::Unknown, |c| c.way(need))
}

// The same, but it waits a moment for a card that is full.
pub fn way(need: Need) -> Way {
    for _ in 1..AGAIN {
        match at_once(need) {
            Way::Full(_) => std::thread::sleep(MOMENT),
            w => return w,
        }
    }
    at_once(need)
}

// For something that only works on the card.
pub fn full(c: &Card, what: &str, least: u32) -> String {
    let needs = (least + c.kept()) as f32 / 1024.0;
    format!(
        "Your graphics card has {} free, and {what} needs about {needs:.1} GB. Close a program that uses it, such as a game or another AI, and try again.",
        c.said()
    )
}

#[cfg(test)]
#[path = "card_tests.rs"]
mod tests;
