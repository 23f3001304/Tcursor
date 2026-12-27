pub mod art;
pub mod atlas;
mod business;
pub mod free;
pub mod kit;
pub mod letters;
pub mod pen;
mod words;

use crate::export::looks::core::state::State;
use crate::export::looks::story::gear::{look, Gear, Tell, Write};
use business::{beside, cards, cuts, number, pointed};
use kit::{soft, LONG};
use words::{big, loose, placed, said, show};

const fn words(key: &'static str, tell: Tell, come: f32, write: Write) -> Gear {
    look(key, tell)
        .time(LONG, come, 4.3)
        .fx("business")
        .ink(write)
}

pub const LOOKS: &[Gear] = &[
    look("free-text", free::tell).fx("text").ink(free::ink),
    look("graphic", art::tell).fx("business").ink(art::ink),
    words(
        "behind-the-window",
        big::behind::tell,
        1.8,
        big::behind::ink,
    )
    .fx("behind")
    .behind(),
    words("word-by-word", soft, 2.8, placed::by_word::ink),
    words("thick-letters", big::solid::tell, 1.6, big::solid::ink)
        .fx("")
        .mesh("letters", |_| (6, 30)),
    look("through-the-letters", big::through::tell)
        .fx("letters-cut")
        .ink(big::through::ink),
    words("typing", soft, 3.1, placed::typing::ink),
    words("flip-board", soft, 2.6, loose::board::ink),
    words("ribbons", |_| State::default(), 1.4, show::ribbons::ink).fx("over"),
    words("decode", soft, 2.6, loose::decode::ink),
    words("wave", soft, 1.9, loose::wave::ink),
    look("spoken-words", |_| State::default())
        .fx("over")
        .ink(said::spoken::ink),
    words("changing-word", soft, 1.0, placed::changing::ink),
    words("rewrite", soft, 3.1, placed::rewrite::ink),
    words("poster", show::poster::tell, 1.7, show::poster::ink),
    words("metal", soft, 1.3, show::metal::ink),
    words("fly-together", soft, 2.0, loose::fly::ink),
    look("pop-word", |_| State::default())
        .time(4.5, 1.0, 3.6)
        .fx("over")
        .ink(said::pop::ink),
    look("name-plate", |_| State::default())
        .time(5.4, 1.5, 3.9)
        .fx("over")
        .ink(cards::name_plate::ink),
    look("title", cards::title::tell)
        .time(4.4, 1.6, 2.9)
        .fx("business")
        .ink(cards::title::ink),
    look("key-points", beside::points::tell)
        .time(6.0, 2.9, 4.7)
        .fx("business")
        .ink(beside::points::ink),
    look("numbered-steps", |_| State::default())
        .fx("over")
        .ink(pointed::steps::ink),
    look("callout", pointed::callout::tell)
        .time(5.4, 2.0, 4.2)
        .fx("business")
        .ink(pointed::callout::ink),
    look("chapters", cards::chapters::tell)
        .time(7.0, 0.9, 6.2)
        .fx("over")
        .ink(cards::chapters::ink),
    look("big-number", number::tell)
        .time(5.4, 2.8, 4.2)
        .fx("business")
        .ink(number::ink),
    look("before-and-after", cuts::halves)
        .time(5.4, 1.3, 4.2)
        .fx("split")
        .ink(cuts::halves_ink),
    look("brand-wipe", cuts::wipe)
        .fx("wipe")
        .ink(cuts::wipe_ink),
    look("slide", cuts::slide).fx("slide"),
    look("end-card", cards::end_card::tell)
        .time(5.4, 2.0, 4.4)
        .fx("business")
        .ink(cards::end_card::ink),
];

#[cfg(test)]
mod tests;
