use super::*;
use crate::edit::art::{patched, Art};
use std::collections::BTreeSet;

fn valid(name: &str, art: &Value) -> Result<Art, String> {
    patched(&Art::default(), art).map_err(|m| format!("{name}: {m}"))
}

fn part<'a>(of: &'a Value, id: &str) -> Option<&'a Value> {
    let all = of["parts"].as_array()?;
    let here = all.iter().find(|p| p["id"] == id);
    here.or_else(|| all.iter().find_map(|p| part(p, id)))
}

fn sorted(sort: Sort) -> Vec<&'static Entry> {
    library().iter().filter(|e| e.kind == sort).collect()
}

#[test]
fn no_two_entries_have_the_same_key_and_what_they_name_is_there() {
    let keys: BTreeSet<&str> = library().iter().map(|e| e.key.as_str()).collect();
    assert_eq!(keys.len(), library().len());
    for e in library() {
        assert!(e.like.is_empty() || ready(&e.like).is_some(), "{}", e.key);
        if !e.is_whole() {
            continue;
        }
        let there = |id: &str| part(e.art(), id).is_some();
        if e.kind == Sort::Form {
            assert!(there(&e.carry), "{} carries {}", e.key, e.carry);
        }
        for id in e.holes.keys() {
            assert!(there(id), "{} has no {id}", e.key);
        }
        for beat in e.room.keys() {
            assert!(
                e.art()["beats"].get(beat).is_some(),
                "{} has no beat {beat}",
                e.key
            );
        }
    }
}

#[test]
fn every_form_goes_into_every_layout_that_takes_it() {
    let mut wrong = Vec::new();
    for l in sorted(Sort::Layout) {
        assert!(part(l.art(), "main").is_some(), "{}", l.key);
        for f in sorted(Sort::Form) {
            let name = format!("{} in {}", f.key, l.key);
            let takes = match l.takes {
                Takes::Photo => false,
                Takes::Flat => f.flat,
                _ => true,
            };
            match mixed(&[f, l]) {
                Err(e) => assert!(!takes, "{name}: {e}"),
                Ok(art) => {
                    assert!(takes, "{name}");
                    wrong.extend(valid(&name, &art).err());
                    let main = &part(&art, "main").unwrap()["art"];
                    assert!(part(main, &f.carry).is_some(), "{name}");
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_headline_of_a_form_goes_up_into_the_layout_or_stays() {
    // form, layout, whether the layout has a headline, whether the form has one
    let all = [
        ("bars-from-the-edge", "two-thirds", true, false),
        ("cut-number", "two-thirds", true, true),
        ("bars-from-the-edge", "one-large-two-small", false, true),
    ];
    for (form, layout, up, stays) in all {
        let art = mixed(&[form, layout].map(|k| entry(k).unwrap())).unwrap();
        let main = &part(&art, "main").unwrap()["art"];
        let has = |of: &Value| {
            of["parts"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["id"] == "head")
        };
        assert_eq!((has(&art), has(main)), (up, stays), "{form} in {layout}");
    }
}

#[test]
fn a_long_headline_gets_smaller_than_the_short_one_it_replaces() {
    let of = ["towers", "a-grid-that-shows"].map(|k| entry(k).unwrap());
    let head = |art: &Value| part(art, "head").unwrap().clone();
    let (was, now) = (head(of[1].art()), head(&mixed(&of).unwrap()));
    assert!(now["text"].as_str().unwrap().starts_with("One track"));
    assert_ne!(was["size"], now["size"]);
}

#[test]
fn a_treatment_and_a_movement_lie_over_a_form_alone_and_over_one_in_a_layout() {
    let form = entry("towers").unwrap();
    let mut wrong = Vec::new();
    for key in ["one-large-two-small", "a-ticket", "five-fields"] {
        let l = entry(key).unwrap();
        for e in [Sort::Treatment, Sort::Movement]
            .into_iter()
            .flat_map(sorted)
        {
            if e.kind == Sort::Movement && e.is_whole() {
                wrong.extend(valid(&e.key, e.art()).err());
                continue;
            }
            for of in [vec![form, e], vec![form, l, e]] {
                wrong.extend(valid(&e.key, &mixed(&of).unwrap()).err());
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn letters_that_run_wider_get_smaller() {
    let get = |k| entry(k).unwrap();
    let size = |of: &[&Entry]| part(&mixed(of).unwrap(), "head").unwrap()["size"].to_string();
    let plain = size(&[get("towers")]);
    assert!(size(&[get("towers"), get("signs-on-a-green-tube")]).contains("* 0.87"));
    assert_eq!(size(&[get("towers"), get("one-red-room")]), plain);
}

#[test]
fn a_veil_lies_over_each_photo_and_the_rest_under_and_over_all() {
    let of = ["half-and-half", "grey-newsprint"].map(|k| entry(k).unwrap());
    let art = mixed(&of).unwrap();
    let (photo, veil) = (
        part(&art, "main").unwrap(),
        part(&art, "main_veil").unwrap(),
    );
    assert_eq!((&photo["w"], &photo["come"]), (&veil["w"], &veil["come"]));
    let of = ["towers", "an-old-reel"].map(|k| entry(k).unwrap());
    let art = mixed(&of).unwrap();
    let last = art["parts"].as_array().unwrap().last().unwrap();
    assert_eq!(
        last["id"],
        of[1].top.as_array().unwrap().last().unwrap()["id"]
    );
}

#[test]
fn the_parts_come_one_after_the_other_in_the_ways_of_the_movement() {
    let of = ["towers", "from-all-sides"].map(|k| entry(k).unwrap());
    let art = mixed(&of).unwrap();
    let come = |i: usize| art["parts"][i]["come"].clone();
    assert_ne!(come(0)["how"], come(1)["how"]);
    assert!(come(1)["at"].as_f64() > come(0)["at"].as_f64());
    assert!(come(0).get("step").is_none());
}

#[test]
fn what_does_not_fit_together_is_said() {
    let get = |k| entry(k).unwrap();
    let two = mixed(&[get("towers"), get("needles")]).unwrap_err();
    assert!(two.contains("both a form"));
    let photo = mixed(&[get("towers"), get("a-magazine-cover")]).unwrap_err();
    assert!(photo.contains("a photo in its main place"));
    let low = mixed(&[get("towers"), get("a-high-horizon")]).unwrap_err();
    assert!(low.contains("stripes-of-years"), "{low}");
    let whole = mixed(&[get("towers"), get("falls-and-piles-up")]).unwrap_err();
    assert!(whole.contains("of its own"));
}

// What somebody asks who does not know what the picture is called, and one of the forms that answer it.
const ASKED: [(&str, &str); 40] = [
    ("where do users drop off", "where-they-drop-out"),
    ("how big is it compared to other things", "giant-and-dot"),
    ("which of these amounts is largest", "towers"),
    ("how much of the budget goes to rent", "fields-of-a-whole"),
    ("who grew fastest since the start", "fan-from-100"),
    (
        "what happened to the temperature over a hundred years",
        "stripes-of-years",
    ),
    ("how many people does one doctor look after", "one-for-many"),
    ("a process that repeats again and again", "ring-of-steps"),
    ("project schedule with overlapping tasks", "weeks-of-work"),
    ("what can I reach in ten minutes from here", "miles-around"),
    ("the same place before and after", "then-now-split"),
    ("a customer testimonial", "said-by"),
    ("one shocking percentage", "cut-number"),
    ("what is inside the earth", "cut-ball"),
    ("did we reach the target", "against-the-goal"),
    ("how did we get from revenue to profit", "steps-of-a-sum"),
    ("top ten songs", "shrinking-list"),
    (
        "one country against all the others over time",
        "one-among-many",
    ),
    ("forecast with uncertainty", "what-may-come"),
    ("when in the week is it busiest", "hours-by-days"),
    (
        "result of the election in parliament",
        "half-circle-of-seats",
    ),
    ("hidden costs below the surface", "under-the-water"),
    ("where do I stand compared to others", "you-are-here"),
    (
        "do two things depend on each other",
        "one-far-from-the-line",
    ),
    ("prioritise by effort and impact", "four-fields"),
    (
        "strengths and weaknesses of two products",
        "a-star-of-qualities",
    ),
    ("organisation of the company", "who-reports-to-whom"),
    ("how a rumour spreads", "it-spreads"),
    ("the bottleneck of a process", "a-narrow-door"),
    ("history of the company with dates", "a-line-of-events"),
    ("compare the features of three plans", "has-it-or-not"),
    ("flight connections from one city", "routes-from-one-place"),
    ("which parts is the machine made of", "lifted-apart"),
    ("from atoms to galaxies", "powers-of-ten"),
    (
        "should I rent or buy, a decision",
        "a-question-with-two-ways",
    ),
    ("arguments on both sides", "for-and-against"),
    ("definition of a difficult term", "what-the-word-means"),
    ("keyboard shortcut", "keys-to-press"),
    ("credits at the end of the film", "the-names-at-the-end"),
    ("website address and call to action", "where-to-find-us"),
];

#[test]
fn a_question_finds_the_form_that_answers_it() {
    let mut wrong = Vec::new();
    for (question, key) in ASKED {
        assert!(entry(key).is_some(), "{key}");
        let found: Vec<&str> = find(question, None, 6)
            .iter()
            .map(|e| e.key.as_str())
            .collect();
        if !found.contains(&key) {
            wrong.push(format!("{question}: {found:?} without {key}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_kind_keeps_the_others_out() {
    let found = find("poster with one word", Some(Sort::Layout), 6);
    assert!(!found.is_empty() && found.iter().all(|e| e.kind == Sort::Layout));
    assert!(find("the of and", None, 6).is_empty());
}
