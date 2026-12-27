use super::looks::{letters, shape};
use super::stage::{choices, ours, set, Shot, LOOSE, SHAPES};
use crate::export::looks::catalog::entry;
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::letters::fonts::{file, EMOJI};
use crate::export::looks::ink::letters::shape::known;
use crate::export::looks::ink::letters::text::Text;
use crate::export::looks::ink::pen::Ink;

const TEXTS: [&str; 5] = [
    "تقريرنا الأسبوعي الجديد يعرض كل الأرقام المهمة لفريقك في مكان واحد هادئ",
    "हमारी नई साप्ताहिक रिपोर्ट आपकी टीम के लिए ज़रूरी हर संख्या एक ही जगह दिखाती है",
    "รายงานประจำสัปดาห์ฉบับใหม่ของเราแสดงตัวเลขสำคัญทั้งหมดสำหรับทีมของคุณไว้ในที่เดียว",
    "نسخة Beta رقم 24 جديدة! Say שלום to all",
    "Ship it 🚀 today 🎉 with ❤️ from 👨‍👩‍👧 and 👍🏽",
];

fn at(look: &str, words: &str, choice: Option<(&str, &str)>, part: f32) -> Ink {
    let e = entry(look).unwrap();
    let set = set(e, Some(words), choice);
    Shot::of(look, &set, SHAPES[0], e.secs * part, e.secs).draw()
}

fn pictures(ink: &Ink) -> usize {
    let own = |q: &&_| shape(q, 6.0).is_some();
    ink.quads.iter().filter(own).count()
}

#[test]
fn words_of_every_script_stay_on_the_page() {
    for e in ours()
        .into_iter()
        .filter(|e| !LOOSE.contains(&e.key.as_str()))
    {
        for choice in choices(e)
            .into_iter()
            .filter(|c| c.map(|c| c.1) != Some("runs-past"))
        {
            for (words, out) in TEXTS.into_iter().flat_map(|t| SHAPES.map(|s| (t, s))) {
                let shot = Shot::of(
                    &e.key,
                    &set(e, Some(words), choice),
                    out,
                    e.secs * 0.6,
                    e.secs,
                );
                let [w, h] = shot.page();
                for b in letters(&shot.draw()) {
                    let on = b[0] > -2.0 && b[1] > -2.0 && b[2] < w + 2.0 && b[3] < h + 2.0;
                    assert!(on, "{} {out:?} {choice:?} {words}: {b:?}", e.key);
                }
            }
        }
    }
}

#[test]
fn shaped_words_keep_their_atlas_too() {
    // The spoken words keep one atlas for each sentence.
    for e in ours().into_iter().filter(|e| e.key != "spoken-words") {
        for words in TEXTS {
            let all = (1..20).map(|i| at(&e.key, words, None, i as f32 / 20.0).atlas.id);
            let mut ids: Vec<u32> = all.filter(|id| *id != 0).collect();
            ids.dedup();
            assert!(ids.len() <= 1, "{} {words}: {ids:?}", e.key);
        }
    }
}

#[test]
fn emoji_have_their_colours_unless_they_are_a_hole() {
    if file(EMOJI).is_none() {
        return;
    }
    for look in ["title", "wave", "metal", "flip-board", "typing", "end-card"] {
        assert!(pictures(&at(look, "Go 🚀", None, 0.55)) > 0, "{look}");
    }
    let hole = at("through-the-letters", "Go 🚀", None, 0.3);
    assert!(pictures(&hole) == 0 && letters(&hole).len() >= 3);
}

#[test]
fn joined_letters_ride_the_wave_as_one() {
    if !known("محمد") {
        return;
    }
    let words = "محمد دار";
    let line = Room {
        wide: 1e6,
        high: 1e6,
        rows: 1,
    };
    let style = crate::export::looks::ink::kit::HEAD;
    let b = Block::fit(Text::new(style, words), 100.0, line, Align::Middle);
    assert_eq!(b.units().len(), 4);
    let ink = at("wave", words, None, 0.5);
    // Two paints lie on each other.
    assert_eq!(letters(&ink).len(), 8);
}

#[test]
fn a_joined_word_has_one_tile_on_the_board() {
    if !known("محمد") {
        return;
    }
    let tiles = |words: &str| letters(&at("flip-board", words, None, 0.6)).len();
    // Two halves of a tile for each of the two texts, and plain letters have tiles of their own.
    assert_eq!(tiles("محمد"), 4);
    assert_eq!(tiles("abcd"), 16);
}
