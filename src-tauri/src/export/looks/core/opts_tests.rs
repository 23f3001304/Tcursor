use super::*;
use crate::export::looks::catalog::{catalog, entry};

fn set(all: &[(&str, LookValue)]) -> BTreeMap<String, LookValue> {
    all.iter()
        .map(|(k, v)| (k.to_string(), v.clone()))
        .collect()
}

fn word(w: &str) -> LookValue {
    LookValue::Word(w.into())
}

#[test]
fn a_colour_is_six_digits_after_a_hash() {
    assert_eq!(rgb("#ff8000"), Some([1.0, 128.0 / 255.0, 0.0]));
    for bad in [
        "ff8000",
        "#ff80",
        "#gg0000",
        "#ff80001",
        "",
        "#\u{e9}\u{e9}\u{e9}",
    ] {
        assert_eq!(rgb(bad), None, "{bad}");
    }
}

#[test]
fn what_was_not_chosen_comes_from_the_catalogue() {
    let (none, some) = (
        set(&[]),
        set(&[("side", word("right")), ("shine", LookValue::Amount(0.9))]),
    );
    let tilt = entry("tilt").unwrap();
    let (plain, own) = (Opts::new(tilt, &none), Opts::new(tilt, &some));
    assert!(plain.is("side", "left") && own.is("side", "right"));
    assert_eq!((plain.pick("side"), own.pick("side")), (0, 1));
    assert_eq!((plain.amount("shine"), own.amount("shine")), (0.5, 0.9));
    assert!(own.is("from", "above"));
}

#[test]
fn a_value_that_makes_no_sense_is_left_out() {
    let odd = set(&[
        ("side", word("upwards")),
        ("shine", LookValue::Amount(7.0)),
        ("from", LookValue::Amount(0.3)),
        ("nobody", word("x")),
    ]);
    let o = Opts::new(entry("tilt").unwrap(), &odd);
    assert!(o.is("side", "left") && o.is("from", "above"));
    assert_eq!(o.amount("shine"), 0.5);
    assert!(!o.has("nobody") && o.words("nobody").is_empty());
}

#[test]
fn shaders_get_picks_and_amounts_in_the_order_of_the_catalogue() {
    let chosen = set(&[("from", word("below")), ("shine", LookValue::Amount(0.25))]);
    let o = Opts::new(entry("tilt").unwrap(), &chosen);
    assert_eq!(o.numbers()[..4], [0.0, 2.0, 0.25, 0.0]);
    for e in &catalog().looks {
        let counted = e
            .set
            .iter()
            .filter(|s| matches!(s.kind, Kind::Pick | Kind::Amount));
        assert!(
            counted.count() <= 8,
            "{} has more settings than a shader can read",
            e.key
        );
    }
}
