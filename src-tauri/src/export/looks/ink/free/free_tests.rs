use super::act::at::{ALPHA, Y};
use super::ends::{finishes, reshaped};
use super::measure::{area, reading};
use super::*;
use crate::edit::words::finish::Kind;
use crate::edit::words::patched;
use serde_json::{json, Value};

fn words(v: Value) -> Words {
    patched(&Words::default(), &v).unwrap_or_else(|e| panic!("{v}: {e}"))
}

fn page() -> Ground {
    Ground {
        size: [1920.0, 1080.0],
        base: STILL,
    }
}

fn said(t: &Turnout) -> String {
    let line = |l: &Vec<Run>| l.iter().map(|r| r.text.trim()).collect::<Vec<_>>().join("");
    t.lines.iter().map(line).collect::<Vec<_>>().join("|")
}

#[test]
fn words_take_turns_and_long_ones_stay_longer() {
    let w = words(json!({"text": "A *wonderful* day\nout", "show": "word"}));
    let all = turnouts(&w, 4.0);
    let each: Vec<String> = all.iter().map(said).collect();
    assert_eq!(each, ["A", "wonderful", "day", "out"]);
    assert!(all[1].len > all[0].len);
    assert_eq!(
        all.iter().map(|t| t.words).collect::<Vec<_>>(),
        [0, 1, 2, 3]
    );
    let last = &all[3];
    assert!(
        (last.from + last.len - 4.0).abs() < 1e-4,
        "it fills its time"
    );
    let one = words(json!({"text": "half*half* done", "show": "word"}));
    assert_eq!(said(&turnouts(&one, 2.0)[0]), "halfhalf");
}

#[test]
fn lines_take_turns_and_a_ring_is_one_line() {
    let w = words(json!({"text": "One two\nthree", "show": "line"}));
    let each: Vec<String> = turnouts(&w, 3.0).iter().map(said).collect();
    assert_eq!(each, ["One two", "three"]);
    let ring = words(json!({"text": "One\ntwo", "spot": {"path": "circle"}}));
    assert_eq!(turnouts(&ring, 3.0)[0].lines.len(), 1);
}

#[test]
fn one_turnout_gives_way_to_the_next_and_none_is_larger() {
    let w = words(json!({"text": "Go extraordinarily", "show": "word", "face": {"size": 0.4}}));
    let at = |t: f32| items(&w, &page(), t, 4.0);
    assert_eq!(at(0.1).len(), 1);
    assert_eq!(at(0.1)[0].set.size, at(3.9)[0].set.size);
    let moving = words(json!({"text": "Go on", "show": "word", "motion": "fade"}));
    let both = (0..80).any(|i| items(&moving, &page(), i as f32 * 0.05, 4.0).len() == 2);
    assert!(both, "the next one begins while the last one leaves");
}

#[test]
fn a_text_on_the_window_is_measured_there() {
    let moved = [[1.0, 0.0, 100.0], [0.0, 1.0, 50.0], [0.0, 0.0, 1.0]];
    let p = Page::of([1920.0, 1080.0], moved);
    let on = Ground::of(
        &p,
        &words(json!({"spot": {"hold": "window"}})),
        [800.0, 432.0],
    );
    assert_eq!(on.size, [1600.0, 864.0]);
    let free = Ground::of(&p, &words(json!({"text": "Hi"})), [800.0, 432.0]);
    assert_eq!(free.size, p.size);
}

#[test]
fn a_finish_comes_when_it_should() {
    let f = |when: &str| {
        words(
            json!({"text": "Hi", "motion": "fade", "finish": [{"look": "ripple", "much": 1, "when": when}]}),
        )
    };
    let much = |when: &str, t: f32| finishes(&f(when), t, 5.0)[Kind::Ripple as usize];
    assert_eq!((much("always", 0.0), much("always", 2.5)), (1.0, 1.0));
    assert_eq!((much("coming", 0.0), much("coming", 2.5)), (1.0, 0.0));
    assert_eq!((much("leaving", 2.5), much("leaving", 5.0)), (0.0, 1.0));
    assert_eq!(
        (much("ends", 0.0), much("ends", 2.5), much("ends", 5.0)),
        (1.0, 0.0, 1.0)
    );
    let on: Vec<bool> = (0..200)
        .map(|i| much("bursts", i as f32 * 0.025) > 0.0)
        .collect();
    let share = on.iter().filter(|v| **v).count();
    assert!((20..90).contains(&share), "{share}");
    let two = json!({"text": "One\ntwo", "show": "line", "finish": [{"look": "glow", "much": 1, "when": "turns"}]});
    let two = words(two);
    let turned: Vec<f32> = (0..50)
        .map(|i| finishes(&two, i as f32 * 0.1, 5.0)[Kind::Glow as usize])
        .collect();
    assert!(turned[0] == 0.0 && turned[49] == 0.0 && turned.contains(&1.0));
    let shape = |look: &str| words(json!({"text": "Hi", "finish": [{"look": look, "much": 1}]}));
    assert_eq!(reshaped(&shape("glow"), 1.0, 5.0), 0.0);
    assert_eq!(reshaped(&shape("liquid"), 1.0, 5.0), 1.0);
}

#[test]
fn formulas_move_letters_and_know_the_click() {
    let w = words(
        json!({"text": "Hi", "play": [{"y": "0 - pulse(click, 0.2, 0.2)", "alpha": "clamp(t)"}]}),
    );
    let mut item = items(&w, &page(), 0.0, 5.0).remove(0);
    item.score.hand.click = Some((2.0, [0.0; 2]));
    let y = |t: f32| item.score.at(0, t)[0].0[Y];
    assert_eq!((y(1.0), y(2.2), y(3.0)), (0.0, -1.0, 0.0));
    assert_eq!(item.score.at(0, 0.5)[0].0[ALPHA], 0.5);
}

#[test]
fn it_is_known_how_long_a_text_can_be_read() {
    let read = |v: Value, len: f32| reading(&words(v), &page(), len);
    let still = read(json!({"text": "Four plain little words"}), 3.0);
    assert!((still.clear - 3.0).abs() < 0.06 && (still.needs - 1.3).abs() < 1e-4);
    let fade = read(json!({"text": "Hello there", "motion": "fade"}), 4.0);
    assert!((2.9..3.9).contains(&fade.clear), "{fade:?}");
    let mad = json!({"text": "Hello", "play": [{"turn": "t * 720"}]});
    assert!(read(mad, 4.0).clear < 1.0);
    let gone = json!({"text": "Hello", "play": [{"alpha": "0.2"}]});
    assert_eq!(read(gone, 4.0).clear, 0.0);
    let fast = read(json!({"text": "One two three four", "show": "word"}), 1.0);
    assert!(fast.clear > fast.needs);
    assert_eq!(read(json!({"text": ""}), 2.0).needs, 0.0);
}

#[test]
fn it_is_known_how_much_room_a_text_takes() {
    let of = |v: Value| area(&words(v), &page(), 3.0);
    let [l, t, r, b] = of(json!({"text": "Hello", "face": {"size": 0.1}}));
    assert!((l + r - 1.0).abs() < 1e-4 && (t + b - 1.0).abs() < 1e-4);
    assert!((0.05..0.2).contains(&(r - l)) && (0.08..0.13).contains(&(b - t)));
    let wide = of(json!({"text": "Hello", "face": {"size": 0.6}}));
    assert!(wide[2] - wide[0] <= 0.861);
    let low = of(json!({"text": "Hello", "spot": {"at": [0.5, 1.0]}}));
    assert!(low[3] > 1.0, "it hangs out of the picture");
}
