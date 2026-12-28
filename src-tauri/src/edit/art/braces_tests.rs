use super::Bit::{Inside, Plain};
use super::*;

fn seen(text: &str) -> Vec<Bit<'_>> {
    let all = bits(text).into_iter();
    all.filter(|b| *b != Plain("")).collect()
}

#[test]
fn what_stands_between_braces_is_told_from_the_rest() {
    let all = [
        Plain("From "),
        Inside("a > b"),
        Plain(" of "),
        Inside("name"),
    ];
    assert_eq!(seen("From { a > b } of {name}"), all);
}

#[test]
fn two_braces_are_one_as_it_is() {
    let all = [
        Plain("film("),
        Plain("{"),
        Plain(" day "),
        Plain("}"),
        Plain(")"),
    ];
    assert_eq!(seen("film({{ day }})"), all);
}

#[test]
fn a_brace_that_never_closes_is_left_out() {
    assert_eq!(seen("so {far"), [Plain("so "), Plain("far")]);
    assert_eq!(seen("so far}"), [Plain("so far"), Plain("}")]);
}
