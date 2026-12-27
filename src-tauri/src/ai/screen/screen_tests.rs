use super::drawn::{page, tool, BLUE, CARD, INK};
use super::*;

fn near(a: &Area, px: [u32; 4]) -> bool {
    let b = Area::of([
        px[0] as f32 / 960.0,
        px[1] as f32 / 540.0,
        px[2] as f32 / 960.0,
        px[3] as f32 / 540.0,
    ]);
    a.same(&b) > 0.85
}

fn find<'a>(s: &'a Screen, name: &str, sort: Sort) -> &'a Thing {
    let hit = s.things.iter().find(|t| t.name == name && t.sort == sort);
    hit.unwrap_or_else(|| panic!("no {sort:?} {name:?} in {:#?}", s.things))
}

#[test]
fn a_page_is_read_as_the_things_on_it() {
    let s = tool(1, "Plan a swim").screen();
    assert!(near(
        &find(&s, "Plan a swim", Sort::Panel).at,
        [710, 470, 220, 46]
    ));
    assert!(near(
        &find(&s, "Long Sand", Sort::Panel).at,
        [12, 104, 176, 40]
    ));
    assert!(near(&find(&s, "", Sort::Picture).at, [230, 115, 700, 332]));
    let head = find(&s, "Long Sand High water today", Sort::Words);
    assert!(head.at.y < 0.06 && head.at.bottom() > 0.15, "{head:?}");
    find(&s, "Lighthouse", Sort::Words);
    let button = s.at(0.86, 0.91).unwrap();
    assert_eq!(button.name, "Plan a swim");
}

#[test]
fn the_words_of_a_button_are_not_a_second_thing() {
    let s = tool(0, "Plan a swim").screen();
    let all = s.things.iter().filter(|t| t.name == "Plan a swim");
    assert_eq!(all.count(), 1);
}

#[test]
fn a_white_card_on_nearly_white_ground_is_found_and_a_round_pill_too() {
    let s = page(960, 540)
        .rect([100, 100, 300, 200], 14, [252, 252, 252])
        .rect([500, 100, 120, 32], 16, BLUE)
        .screen();
    let panels: Vec<&Thing> = s.things.iter().filter(|t| t.sort == Sort::Panel).collect();
    assert!(
        panels.iter().any(|t| near(&t.at, [100, 100, 300, 200])),
        "{panels:?}"
    );
    assert!(
        panels.iter().any(|t| near(&t.at, [500, 100, 120, 32])),
        "{panels:?}"
    );
}

#[test]
fn a_wide_gap_and_the_edge_of_a_card_part_the_words_of_one_line() {
    let mut p = page(960, 540).rect([400, 90, 200, 60], 8, CARD);
    p = p.words(100, 100, 20, "Water", INK);
    p = p.words(300, 100, 20, "Wind", INK);
    p = p.words(410, 100, 20, "Sunrise", INK);
    let line: Vec<_> = p.said.drain(..).flatten().collect();
    p.said.push(line);
    let s = p.screen();
    find(&s, "Water", Sort::Words);
    find(&s, "Wind", Sort::Words);
    find(&s, "Sunrise", Sort::Panel);
}

#[test]
fn room_for_words_is_where_nothing_is() {
    let s = tool(0, "Plan a swim").screen();
    let best = s.plain.first().expect("some room");
    for t in s.things.iter().filter(|t| t.sort != Sort::Panel) {
        assert!(t.at.meet(best).size() < 1e-4, "{best:?} covers {t:?}");
    }
    assert!(
        best.right() < 0.24,
        "the empty foot of the side bar: {best:?}"
    );
}

// Prints what is found in a recording: TCURSOR_FOLDER=<project> TCURSOR_AT=<ms> ... --ignored --nocapture
#[test]
#[ignore]
fn read_the_given_recording() {
    use crate::ai::director::eyes::{live::LiveEyes, Eyes};
    let given = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k}"));
    let folder = given("TCURSOR_FOLDER").into();
    let mut eyes = LiveEyes::new(&crate::session::paths::ProjectPaths { folder });
    let f = eyes
        .recording(given("TCURSOR_AT").parse().unwrap())
        .unwrap();
    let now = std::time::Instant::now();
    let said = crate::platform::read_words(&f.px, f.w, f.h);
    let read = now.elapsed();
    let s = Screen::of(&f, &said);
    println!("read in {read:?}, all in {:?}", now.elapsed());
    for t in &s.things {
        let a = t.at;
        println!(
            "{:?} {:.3} {:.3} {:.3} {:.3} {}",
            t.sort, a.x, a.y, a.w, a.h, t.name
        );
    }
    println!("plain {:?}", s.plain);
}
