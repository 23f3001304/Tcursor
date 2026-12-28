use super::*;
use crate::edit::object::Kind;

#[test]
fn only_what_changes_the_shape_changes_its_file() {
    let o = Object {
        id: "o1".into(),
        kind: Kind::Thing,
        points: vec![[0.4, 0.4, 1.0]],
        ..Object::default()
    };
    let named = Object {
        name: "Logo".into(),
        round: 8.0,
        ..o.clone()
    };
    assert_eq!(mark(&o), mark(&named));
    let longer = Object {
        end_ms: 4000,
        ..o.clone()
    };
    assert_ne!(mark(&o), mark(&longer), "there is more to look at");
    let more = Object {
        points: vec![[0.4, 0.4, 1.0], [0.6, 0.4, 0.0]],
        ..o.clone()
    };
    assert_ne!(mark(&o), mark(&more));
}
