use super::*;

#[test]
fn a_moment_is_read_by_its_second() {
    assert_eq!(film("@screen"), Some(Film::Screen));
    assert_eq!(film("@cam"), Some(Film::Cam));
    assert_eq!(film("@12.5"), Some(Film::Moment(12_500)));
    assert_eq!(film("@3s"), Some(Film::Moment(3000)));
    for none in ["", "screen", "@", "@window", "@-2", "@nan", "logo-1a2b"] {
        assert_eq!(film(none), None, "{none}");
    }
}

#[test]
fn a_mark_without_a_size_is_left_out() {
    let mut s = Shown {
        marks: vec![Mark {
            on: vec![[0.1, 0.1, 0.0, 0.2], [0.1, 0.1, 0.4, 0.05]],
            secs: f32::NAN,
            ..Mark::default()
        }],
        ..Shown::default()
    };
    s.tidy();
    assert_eq!(s.marks[0].on, [[0.1, 0.1, 0.4, 0.05]]);
    assert_eq!(s.marks[0].secs, 0.0);
}
