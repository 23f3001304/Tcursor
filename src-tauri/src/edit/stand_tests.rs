use super::*;

#[test]
fn a_change_is_laid_over_what_is_there() {
    let one = stood(&Stand::default(), &json!({"at": [0.2, -0.1], "alpha": 0.4})).unwrap();
    assert_eq!((one.at, one.alpha, one.light), ([0.2, -0.1], 0.4, 1.0));
    let two = stood(&one, &json!({"alpha": null, "dark": 0.8})).unwrap();
    assert_eq!((two.at, two.alpha, two.dark), ([0.2, -0.1], 1.0, Some(0.8)));
    let back = json!({"at": null, "dark": null});
    assert!(stood(&two, &back).unwrap().is_usual());
}

#[test]
fn numbers_stay_in_their_bounds_and_wrong_keys_are_named() {
    let far = json!({"at": [9.0, -9.0], "size": 0.0, "alpha": 3.0, "light": 9.0, "soft": -1.0});
    let s = stood(&Stand::default(), &far).unwrap();
    assert_eq!((s.at, s.size, s.alpha), ([1.5, -1.5], 0.1, 1.0));
    assert_eq!((s.light, s.soft), (2.0, Some(0.0)));
    let why = stood(&Stand::default(), &json!({"opacity": 0.5})).unwrap_err();
    assert!(why.contains("opacity") && why.contains("alpha"), "{why}");
}

#[test]
fn only_what_is_not_as_usual_is_written_down() {
    assert_eq!(serde_json::to_value(Stand::default()).unwrap(), json!({}));
}
