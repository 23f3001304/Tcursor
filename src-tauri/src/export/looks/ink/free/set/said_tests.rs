use super::*;

fn plain(line: &[Run]) -> Vec<(&str, bool, bool)> {
    let one = |r: &'_ Run| (r.accent, r.gap);
    let both = line.iter().map(one);
    let texts = line.iter().map(|r| r.text.as_str());
    texts.zip(both).map(|(t, (a, g))| (t, a, g)).collect()
}

#[test]
fn stars_make_an_accent_and_spaces_stay_between_the_runs() {
    let all = read("Move a *card* now", Case::Typed);
    let want = [
        ("Move a", false, false),
        ("card", true, true),
        ("now", false, true),
    ];
    assert_eq!(plain(&all[0]), want);
    let all = read("un*believ*able", Case::Upper);
    let want = [
        ("UN", false, false),
        ("BELIEV", true, false),
        ("ABLE", false, false),
    ];
    assert_eq!(plain(&all[0]), want);
}

#[test]
fn a_star_alone_is_a_star() {
    assert_eq!(
        plain(&read("5 * 3", Case::Typed)[0]),
        [("5 * 3", false, false)]
    );
    assert_eq!(
        plain(&read("{hey}", Case::Typed)[0]),
        [("{hey}", false, false)]
    );
}

#[test]
fn lines_are_kept_and_empty_ones_at_the_ends_are_not() {
    let all = read("\n\nOne\n\ntwo \n\n", Case::Typed);
    assert_eq!(all.len(), 3);
    assert_eq!((all[0][0].text.as_str(), all[1].len()), ("One", 0));
    assert!(read("  \n ", Case::Typed).is_empty());
}

#[test]
fn a_number_counts_and_has_room_for_its_longest_form() {
    let all = read("${1,250>980.5}k", Case::Typed);
    let c = all[0][1].count.clone().unwrap();
    assert_eq!(plain(&all[0])[0].0, "$");
    assert_eq!(all[0][1].text, "1,250.0");
    assert_eq!((c.at(0.0), c.at(1.0)), ("1,250.0".into(), "980.5".into()));
    let c = Count::of("0>12000").unwrap();
    assert_eq!((c.at(0.5), c.longest()), ("6000".into(), "12000".into()));
    assert_eq!(Count::of("-1,000>1").unwrap().at(0.0), "-1,000");
}
