use super::*;

fn typing(from: u32, to: u32) -> Moment {
    Moment::new(from, to, What::Typing(1))
}
fn click(t: u32) -> Moment {
    Moment::new(t, t, What::Clicks(vec![(0.5, 0.5, "center")]))
}
fn sorted(mut m: Vec<Moment>) -> Vec<Moment> {
    m.sort_by_key(|x| x.from);
    m
}
fn clicks_in(m: &[Moment]) -> usize {
    m.iter()
        .map(|x| match &x.what {
            What::Clicks(at) => at.len(),
            _ => 0,
        })
        .sum()
}

#[test]
fn what_fits_is_left_alone() {
    let m = vec![click(0), Moment::new(5, 900, What::Field)];
    assert_eq!(fit(m.clone(), |_| true), m);
}

#[test]
fn hints_go_first_then_typing_joins_and_clicks_are_touched_last() {
    let m = sorted(vec![
        Moment::new(100, 900, What::Field),
        typing(1_000, 2_000),
        typing(3_000, 4_000),
        click(4_500),
        click(5_000),
    ]);
    assert_eq!(fit(m.clone(), |m| m.len() <= 4).len(), 4);
    let joined = fit(m.clone(), |m| m.len() <= 3);
    assert_eq!(joined[0], Moment::new(1_000, 4_000, What::Typing(2)));
    assert_eq!(joined.len(), 3, "both clicks still have their own line");
    let tight = fit(m, |m| m.len() <= 2);
    assert_eq!(clicks_in(&tight), 2, "joined, not lost: {tight:?}");
}

#[test]
fn a_long_recording_is_told_to_its_end_with_every_click_counted() {
    let m: Vec<Moment> = (0..4_000).map(|i| click(i * 1_000)).collect();
    let out = fit(m, |m| m.len() <= 100);
    assert!(out.len() <= 100);
    assert_eq!(clicks_in(&out), 4_000);
    assert_eq!((out[0].from, out.last().unwrap().to), (0, 3_999_000));
}

#[test]
fn a_steady_stream_of_clicks_is_told_in_stretches_and_not_as_one_blur() {
    let m: Vec<Moment> = (0..4_000).map(|i| click(i * 1_000)).collect();
    let out = fit(m, |m| m.len() <= 400);
    assert!((200..=400).contains(&out.len()), "{} lines", out.len());
}

#[test]
fn clicks_spread_out_stay_apart_longer_than_clicks_close_together() {
    let m: Vec<Moment> = [0, 500, 1_000, 60_000, 120_000].map(click).into();
    let out = fit(m, |m| m.len() <= 3);
    assert_eq!(
        out.iter().map(|m| (m.from, m.to)).collect::<Vec<_>>(),
        [(0, 1_000), (60_000, 60_000), (120_000, 120_000)]
    );
}

#[test]
fn speech_gets_shorter_but_its_times_reach_the_end() {
    let m: Vec<Moment> = (0..200)
        .map(|i| {
            Moment::new(
                i * 5_000,
                i * 5_000 + 4_000,
                What::Said("some words ".repeat(9).trim().into()),
            )
        })
        .collect();
    let out = fit(m, |m| m.len() <= 20);
    assert!(out.len() <= 20);
    assert_eq!(out.last().unwrap().to, 999_000);
    for x in &out {
        let What::Said(t) = &x.what else { panic!() };
        assert!(t.chars().count() <= SAID_MAX + 3);
    }
}

#[test]
fn when_nothing_can_ever_fit_it_still_stops() {
    let out = fit(vec![click(0), typing(1_000, 2_000), click(9_000)], |_| {
        false
    });
    assert_eq!(out.len(), 2);
}
