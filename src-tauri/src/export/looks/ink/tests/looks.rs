use super::stage::{choices, ours, set, Set, Shot, LOOSE, SHAPES};
use crate::export::looks::catalog::{entry, Entry, Place, MAX_WORDS};
use crate::export::looks::ink::pen::{Ink, Quad};
use crate::export::looks::story::gear;

const LONG: &str =
    "Our new weekly report shows every number that matters to your team, in one quiet place";

// The box of a filled shape of this kind on the page, if it can be seen: 0 is a box, 1 a letter, 6 an emoji.
pub fn shape(q: &Quad, kind: f32) -> Option<[f32; 4]> {
    let q = &q.0;
    let filled = q[1][2] == kind && q[4][3] == 0.0 && q[4][2] < -1e5 && q[4][1] == 0.0;
    let seen = q[6][0].to_bits() != 0 && q[9][2] > 1.0 && q[9][3] > 1.0;
    let reach = q[1][3] / 2.0 * kind.min(1.0);
    let on = [
        q[2][0] + reach,
        q[2][1] + reach,
        q[2][2] - reach,
        q[2][3] - reach,
    ];
    if !filled || !seen {
        return None;
    }
    let put = |x: f32, y: f32| {
        [
            q[0][0] * x + q[0][2] * y + q[1][0],
            q[0][1] * x + q[0][3] * y + q[1][1],
        ]
    };
    let all = [
        put(on[0], on[1]),
        put(on[2], on[1]),
        put(on[0], on[3]),
        put(on[2], on[3]),
    ];
    let of = |i: usize, f: fn(f32, f32) -> f32| all.iter().map(|p| p[i]).reduce(f).unwrap();
    let [mut x0, mut y0, mut x1, mut y1] = [
        of(0, f32::min),
        of(1, f32::min),
        of(0, f32::max),
        of(1, f32::max),
    ];
    // Only what its clip leaves of it, as long as the clip is upright.
    if q[8][1] == 0.0 && q[8][2] == 0.0 {
        let clip = |i: usize| {
            let (k, half) = (q[8][i * 3], q[9][2 + i]);
            [(-half - q[9][i]) / k, (half - q[9][i]) / k]
        };
        let ([a, c], [b, d]) = (clip(0), clip(1));
        (x0, y0, x1, y1) = (x0.max(a), y0.max(b), x1.min(c), y1.min(d));
    }
    (x1 > x0 && y1 > y0).then_some([x0, y0, x1, y1])
}

pub fn letters(ink: &Ink) -> Vec<[f32; 4]> {
    let one = |q| shape(q, 1.0).or_else(|| shape(q, 6.0));
    ink.quads.iter().filter_map(one).collect()
}

fn each(test: impl Fn(&'static Entry, &Set)) {
    for e in ours() {
        for choice in choices(e) {
            for words in [None, Some("Hi"), Some(LONG)] {
                test(e, &set(e, words, choice));
            }
        }
    }
}

#[test]
fn every_look_of_these_groups_has_its_drawing() {
    assert_eq!(ours().len(), 28);
    for e in ours() {
        let g = gear(&e.key).unwrap_or_else(|| panic!("{} has no gear", e.key));
        assert_eq!(g.ink.is_some(), e.key != "slide", "{}", e.key);
    }
}

#[test]
fn words_stay_on_the_page_in_every_shape() {
    each(|e, set| {
        let runs = set.values().any(|v| format!("{v:?}").contains("runs-past"));
        if LOOSE.contains(&e.key.as_str()) || runs {
            return;
        }
        for out in SHAPES {
            for part in [0.6, 0.68] {
                let shot = Shot::of(&e.key, set, out, e.secs * part, e.secs);
                let [w, h] = shot.page();
                for [x0, y0, x1, y1] in letters(&shot.draw()) {
                    let on = x0 > -1.0 && y0 > -1.0 && x1 < w + 1.0 && y1 < h + 1.0;
                    assert!(
                        on,
                        "{} {out:?} {part} {set:?}: {:?}",
                        e.key,
                        [x0, y0, x1, y1]
                    );
                }
            }
        }
    });
}

#[test]
fn labels_stay_on_the_page_wherever_they_point() {
    let looks = ["callout", "numbered-steps", "pop-word"];
    for e in ours()
        .into_iter()
        .filter(|e| looks.contains(&e.key.as_str()))
    {
        for words in [None, Some(LONG)] {
            for (choice, out) in choices(e).into_iter().flat_map(|c| SHAPES.map(|o| (c, o))) {
                for at in [[20.0, 20.0], [1300.0, 20.0], [20.0, 720.0], [1300.0, 720.0]] {
                    let mut shot = Shot::of(&e.key, &set(e, words, choice), out, 2.5, 5.4);
                    shot.at = Some(at);
                    let ([w, h], ink) = (shot.page(), shot.draw());
                    let boxes = ink.quads.iter().filter_map(|q| shape(q, 0.0));
                    // The pulse around the dot may touch the edge.
                    let boxes = boxes.filter(|b| b[2] - b[0] > 130.0);
                    for [x0, y0, x1, y1] in letters(&ink).into_iter().chain(boxes) {
                        let on = x0 > -1.0 && y0 > -1.0 && x1 < w + 1.0 && y1 < h + 1.0;
                        assert!(on, "{} {out:?} {at:?} {choice:?} {words:?}", e.key);
                    }
                }
            }
        }
    }
}

#[test]
fn letters_at_rest_do_not_lie_on_each_other() {
    let still = [
        "word-by-word",
        "typing",
        "changing-word",
        "name-plate",
        "title",
        "key-points",
        "numbered-steps",
        "callout",
        "big-number",
        "end-card",
        "behind-the-window",
    ];
    let size = |b: [f32; 4]| (b[2] - b[0]).max(0.0) * (b[3] - b[1]).max(0.0);
    each(|e, set| {
        if !still.contains(&e.key.as_str()) || format!("{set:?}").contains("runs-past") {
            return;
        }
        for out in SHAPES {
            let all = letters(&Shot::of(&e.key, set, out, e.secs * 0.6, e.secs).draw());
            for (i, a) in all.iter().enumerate() {
                for b in &all[..i] {
                    let both = [
                        a[0].max(b[0]),
                        a[1].max(b[1]),
                        a[2].min(b[2]),
                        a[3].min(b[3]),
                    ];
                    let much = size(both) > 0.45 * size(*a).min(size(*b));
                    assert!(!much, "{} {out:?} {set:?}: {a:?} {b:?}", e.key);
                }
            }
        }
    });
}

#[test]
fn a_block_starts_and_ends_with_an_empty_page() {
    each(|e, set| {
        if e.whole || e.place == Place::Cut {
            return;
        }
        for len in [0.6, e.secs, 40.0] {
            for run in [0.0, len] {
                let n = Shot::of(&e.key, set, SHAPES[0], run, len)
                    .draw()
                    .quads
                    .len();
                assert_eq!(n, 0, "{} at {run} of {len} {set:?}", e.key);
            }
        }
    });
}

#[test]
fn the_last_frame_of_a_change_over_is_the_next_clip_alone() {
    let last = |key: &str| {
        let e = entry(key).unwrap();
        let last = e.secs - 1.0 / 60.0;
        Shot::of(key, &set(e, None, None), SHAPES[0], last, e.secs).draw()
    };
    let all = last("through-the-letters").quads;
    let seen: Vec<_> = all.iter().map(|q| shape(q, 0.0)).collect();
    assert_eq!(seen, [Some([0.0, 0.0, 1920.0, 1080.0])]);
    assert!(last("brand-wipe").quads.is_empty());
    assert!(last("before-and-after").quads.is_empty());
}

#[test]
fn a_frame_takes_few_quads_and_all_of_them_are_numbers() {
    each(|e, set| {
        for part in [0.1, 0.3, 0.5, 0.9] {
            let ink = Shot::of(&e.key, set, SHAPES[0], e.secs * part, e.secs).draw();
            assert!(ink.quads.len() < 2000, "{}: {}", e.key, ink.quads.len());
            let plain = |q: &Quad| q.0.iter().flatten().all(|v| v.is_finite());
            assert!(ink.quads.iter().all(plain), "{} {part}", e.key);
        }
    });
}

#[test]
fn the_same_words_keep_the_same_atlas() {
    for e in ours() {
        for words in [None, Some(LONG)] {
            let set = set(e, words, None);
            let at = |part: f32| Shot::of(&e.key, &set, SHAPES[0], e.secs * part, e.secs).draw();
            let all = (1..20).map(|i| at(i as f32 / 20.0));
            let mut ids: Vec<u32> = all.map(|i| i.atlas.id).filter(|id| *id != 0).collect();
            ids.dedup();
            assert!(ids.len() <= 1, "{}: {ids:?}", e.key);
        }
    }
}

#[test]
fn other_words_get_another_atlas() {
    let id = |words: &str| {
        let all = ours();
        let e = all.iter().find(|e| e.key == "name-plate").unwrap();
        let set = set(e, Some(words), None);
        Shot::of(&e.key, &set, SHAPES[0], 2.6, 5.3).draw().atlas.id
    };
    assert_eq!(id("Hello you"), id("Hello you"));
    assert_ne!(id("Hello you"), id("Hello them"));
}

#[test]
fn no_text_can_break_a_look() {
    let many = "word ".repeat(MAX_WORDS / 5);
    let one = "W".repeat(MAX_WORDS);
    let odd = [
        "",
        " \t\n ",
        "\u{200b}\u{fe0f}\u{0}",
        "\u{1f600}\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467} \u{1f1e9}\u{1f1ea}",
        "e\u{301}\u{301}\u{301}\u{301} \u{301}",
        "\u{0645}\u{0631}\u{062d}\u{0628}\u{0627} \u{05e9}\u{05dc}\u{05d5}\u{05dd}",
        "\u{0928}\u{092e}\u{0938}\u{094d}\u{0924}\u{0947} \u{0e2a}\u{0e27}\u{0e31}\u{0e2a}",
        "\u{4f60}\u{597d}\u{ff0c}\u{4e16}\u{754c}",
        "\u{10ffff}\u{e000}",
        ",,;;,",
        "1/0 -0,000,.5",
        &many,
        &one,
    ];
    for e in ours() {
        for words in odd {
            let set = set(e, Some(words), None);
            for (out, s, len) in [
                (SHAPES[0], 0.0, 0.05),
                (SHAPES[2], 1.0, e.secs),
                ((64, 640), 1.0, 600.0),
            ] {
                for part in [0.02, 0.5, 0.97] {
                    let mut shot = Shot::of(&e.key, &set, out, len * part, len);
                    shot.s = s;
                    shot.draw();
                }
            }
        }
    }
}
