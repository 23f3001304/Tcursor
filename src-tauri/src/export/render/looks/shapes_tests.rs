use super::*;
use crate::objects::film::Writer;

fn project(name: &str) -> ProjectPaths {
    let folder = std::env::temp_dir().join(format!("tc-shapes-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    ProjectPaths { folder }
}

fn card() -> Object {
    Object {
        id: "o1".into(),
        rect: Some([0.2, 0.2, 0.4, 0.4]),
        round: 16.0,
        start_ms: 1000,
        end_ms: 5000,
        ..Object::default()
    }
}

#[test]
fn a_box_is_there_without_a_file_and_comes_and_goes_softly() {
    let mut s = Shapes::new(&project("box"), 10_000, vec![card()]);
    assert!(s.at("o1", 999).is_none() && s.at("o1", 5000).is_none() && s.at("o2", 2000).is_none());
    assert_eq!(s.at("o1", 1100).unwrap().there, 0.5);
    assert_eq!(s.at("o1", 4900).unwrap().there, 0.5);
    let full = s.at("o1", 3000).unwrap();
    assert_eq!(full.there, 1.0);
    assert!(matches!(full.form, Form::Box { round, .. } if round == 16.0));
}

#[test]
fn an_object_that_is_there_to_the_end_does_not_fade_at_it() {
    let o = Object {
        start_ms: 0,
        end_ms: 10_000,
        ..card()
    };
    let mut s = Shapes::new(&project("ends"), 10_000, vec![o]);
    assert_eq!(s.at("o1", 0).unwrap().there, 1.0);
    assert_eq!(s.at("o1", 10_020).unwrap().there, 1.0);
}

#[test]
fn a_shape_that_was_found_since_is_shown_after_a_change() {
    let (paths, o) = (
        project("found"),
        Object {
            kind: Kind::Person,
            ..card()
        },
    );
    let mut s = Shapes::new(&paths, 10_000, vec![o.clone()]);
    assert!(s.at("o1", 3000).is_none());
    let mut w = Writer::new(&file(&paths, &o), (4, 2), 1000).unwrap();
    w.add(1000, Seen::Sheet(vec![0, 9, 9, 0, 0, 9, 9, 0]))
        .unwrap();
    w.add(3500, Seen::Nothing).unwrap();
    w.done(5000).unwrap();
    s.change(vec![o]);
    let Some(Form::Sheet { key, size, .. }) = s.at("o1", 3000).map(|s| s.form) else {
        panic!("it was not found");
    };
    assert_eq!((key.1, size), (0, (4, 2)));
    assert!(s.at("o1", 4000).is_none());
}
